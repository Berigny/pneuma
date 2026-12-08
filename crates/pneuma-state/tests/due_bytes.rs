//! T24 (contract, section 12.4): the due events, encoded, are
//! byte-identical across processes. A test binary of its own, with no test
//! harness: run with `--encode`, it folds every vector log item by item
//! and writes each event due at each seq, as `seal` encodes it; run as a
//! test, it runs itself twice as that, in two processes that differ in
//! time zone, locale, working folder and the order they fold the logs in,
//! and checks that both write what this process encodes, byte for byte,
//! and that each event's id is the one the vectors carry at its seq.

// Runs itself as a child process, reads its arguments and writes its
// result to stdout, which the library never does.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]
// Outside #[test] functions, as a harness-free binary is, the test unwraps
// as the others do.
#![allow(clippy::unwrap_used)]

mod common;

use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};

use common::{cases, log, name, shipped};
use pneuma_profile::seal;
use pneuma_state::State;
use serde_json::Value;

/// The test's name, for a filter given to `cargo test` and for tools that
/// list tests.
const NAME: &str = "t24_due_events_are_byte_identical_across_processes";

/// Every vector log, the scripted sessions then the random logs.
fn every_case() -> Vec<Value> {
    let mut all = cases("sessions.json");
    all.extend(cases("random.json"));
    all
}

/// One log's due events at each seq, one line each: the case, the seq, the
/// id and the bytes `seal` gives, tab-separated.
fn encode_case(case: &Value) -> Vec<u8> {
    let name = name(case);
    let mut state = State::new(shipped());
    let mut out = Vec::new();
    for item in log(case) {
        state.apply(&item).unwrap();
        let now = state.head_period().unwrap();
        for event in state.due_events(now).unwrap() {
            let (id, bytes) = seal(&event).unwrap();
            assert!(
                !bytes.contains(&b'\n') && !bytes.contains(&b'\t'),
                "one line"
            );
            write!(out, "{name}\t{}\t{}\t", item.seq.0, id.as_str()).unwrap();
            out.extend_from_slice(&bytes);
            out.push(b'\n');
        }
    }
    out
}

/// Every log's lines in the cases' order, the logs folded in that order or
/// the reverse.
fn encode(reverse: bool) -> Vec<u8> {
    let all = every_case();
    let mut parts: Vec<(usize, Vec<u8>)> = Vec::new();
    let mut order: Vec<usize> = (0..all.len()).collect();
    if reverse {
        order.reverse();
    }
    for i in order {
        parts.push((i, encode_case(&all[i])));
    }
    parts.sort_by_key(|(i, _)| *i);
    parts.into_iter().flat_map(|(_, p)| p).collect()
}

/// Runs this binary with `--encode` and more arguments, under the
/// variables given, in the folder given or this one's.
fn child(extra: &[&str], vars: &[(&str, &str)], folder: Option<&Path>) -> Child {
    let exe = std::env::current_exe().unwrap();
    let mut cmd = Command::new(&exe);
    cmd.arg("--encode")
        .args(extra)
        .envs(vars.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    if let Some(f) = folder {
        cmd.current_dir(f);
    }
    cmd.spawn().unwrap()
}

fn output(child: Child) -> Vec<u8> {
    let Output { status, stdout, .. } = child.wait_with_output().unwrap();
    assert!(status.success(), "the encoding process failed: {status}");
    stdout
}

/// The first line two encodings differ at, for a failure's message.
fn first_difference(a: &[u8], b: &[u8]) -> String {
    let (la, lb): (Vec<&[u8]>, Vec<&[u8]>) = (
        a.split(|c| *c == b'\n').collect(),
        b.split(|c| *c == b'\n').collect(),
    );
    for (i, (x, y)) in la.iter().zip(&lb).enumerate() {
        if x != y {
            return format!("line {}: {}", i + 1, String::from_utf8_lossy(x));
        }
    }
    format!("{} lines, not {}", lb.len(), la.len())
}

/// The ids each line names, by case and seq, against the vectors' steps.
fn check_ids(encoded: &[u8]) -> usize {
    let mut lines = encoded
        .split(|c| *c == b'\n')
        .filter(|l| !l.is_empty())
        .map(|l| {
            let text = std::str::from_utf8(l).unwrap();
            let mut f = text.splitn(4, '\t');
            let (case, seq, id) = (f.next().unwrap(), f.next().unwrap(), f.next().unwrap());
            (case.to_string(), seq.to_string(), id.to_string())
        })
        .peekable();
    let mut events = 0;
    for case in every_case() {
        let name = name(&case);
        for step in case["expect"]["steps"].as_array().unwrap() {
            let seq = step["seq"].as_str().unwrap();
            for want in step["due"].as_array().unwrap() {
                let (c, s, id) = lines.next().unwrap_or_default();
                assert_eq!((c.as_str(), s.as_str()), (name, seq), "{name} seq {seq}");
                assert_eq!(id, want.as_str().unwrap(), "{name} seq {seq}");
                events += 1;
            }
        }
    }
    assert!(lines.peek().is_none(), "lines past the vectors' events");
    events
}

/// The test-harness options that take a value, which is not a filter.
const VALUED: [&str; 6] = [
    "--test-threads",
    "--format",
    "--color",
    "--logfile",
    "--shuffle-seed",
    "-Z",
];

/// Whether the harness arguments select this test: no `--ignored`, a
/// filter that matches its name or none, and no `--skip` that matches it;
/// with `--exact`, a match is the whole name.
fn selected(args: &[String]) -> bool {
    let exact = args.iter().any(|a| a == "--exact");
    let matches = |f: &str| if exact { f == NAME } else { NAME.contains(f) };
    let (mut filters, mut skips): (Vec<&str>, Vec<&str>) = (Vec::new(), Vec::new());
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        if a == "--ignored" {
            return false;
        } else if a == "--skip" {
            skips.extend(rest.next().map(String::as_str));
        } else if let Some(v) = a.strip_prefix("--skip=") {
            skips.push(v);
        } else if VALUED.contains(&a.as_str()) {
            rest.next();
        } else if !a.starts_with('-') {
            filters.push(a.as_str());
        }
    }
    (filters.is_empty() || filters.iter().any(|f| matches(f))) && !skips.iter().any(|f| matches(f))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut stdout = std::io::stdout().lock();
    if args.iter().any(|a| a == "--encode") {
        let reverse = args.iter().any(|a| a == "--reverse");
        stdout.write_all(&encode(reverse)).unwrap();
        return;
    }
    if args.iter().any(|a| a == "--list") {
        if selected(&args) {
            writeln!(stdout, "{NAME}: test").unwrap();
        }
        return;
    }
    if !selected(&args) {
        writeln!(stdout, "\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out\n").unwrap();
        return;
    }
    writeln!(stdout, "\nrunning 1 test").unwrap();
    let a = child(&[], &[("TZ", "UTC"), ("LC_ALL", "C"), ("LANG", "C")], None);
    let exe = std::env::current_exe().unwrap();
    let b = child(
        &["--reverse"],
        &[
            ("TZ", "Pacific/Chatham"),
            ("LC_ALL", "tr_TR.UTF-8"),
            ("LANG", "tr_TR.UTF-8"),
        ],
        exe.parent(),
    );
    let a = std::thread::spawn(move || output(a));
    let b = std::thread::spawn(move || output(b));
    let here = encode(false);
    let (a, b) = (a.join().unwrap(), b.join().unwrap());
    assert!(a == here, "first process: {}", first_difference(&here, &a));
    assert!(b == here, "second process: {}", first_difference(&here, &b));
    // Every event the vectors list as due, each once: the contract's count
    // (section 12.4, T24).
    let events = check_ids(&here);
    assert_eq!(events, 1564);
    writeln!(
        stdout,
        "test {NAME} ... ok ({events} events, {} bytes, alike in three processes)\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n",
        here.len()
    )
    .unwrap();
}
