//! The generated vault (contract section 7): the plan against the Python
//! reference's vectors, the stated shape at 50,000 records, a small vault
//! built through the real write path on both logs, and, in a release
//! build, the 2,000-record vault built in two processes whose outputs
//! are compared byte for byte (foundation 5.11).

#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use pneuma_store::{MemLog, SqliteLog};
use pneuma_synth::generate::{
    build, digest, event_bytes, holds, lognormal, pow2, prefix, queries, roots, Closed, Delivery,
    Plan, CHECK_RECORDS, RECORDS, SEED, TOOL_KINDS,
};
use pneuma_synth::shape::{quantile, Shape, BOUNDS};
use pneuma_synth::words::Words;
use pneuma_synth::Runner;
use pneuma_vault::Ledger;
use serde_json::Value;

fn cases() -> Vec<Value> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spikes/vectors/synth/generated.json");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(v["contract"], "synth");
    v["cases"].as_array().unwrap().clone()
}

fn case(name: &str) -> Value {
    cases()
        .into_iter()
        .find(|c| c["name"] == name)
        .unwrap_or_else(|| panic!("no case {name}"))
}

fn num<T: std::str::FromStr>(v: &Value) -> T
where
    T::Err: std::fmt::Debug,
{
    v.as_str().unwrap().parse().unwrap()
}

fn strings(v: &[u64]) -> Value {
    v.iter().map(|x| Value::String(x.to_string())).collect()
}

#[test]
fn every_case_is_run() {
    let names: Vec<String> = cases()
        .iter()
        .map(|c| c["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        names,
        [
            "P1-roots",
            "P2-pow2",
            "P3-lognormal",
            "P4-prefix-empty",
            "P5-prefix-cut",
            "P6-plan-2000",
            "P7-plan-50000",
            "P8-seed-0",
            "P9-no-records",
            "P10-bounds"
        ]
    );
}

#[test]
fn p1_the_roots() {
    let got: Vec<String> = roots().iter().map(u128::to_string).collect();
    let want: Vec<String> = case("P1-roots")["expect"]["roots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_str().unwrap().to_string())
        .collect();
    assert_eq!(got, want);
}

#[test]
fn p2_powers_of_two() {
    let c = case("P2-pow2");
    let got: Vec<u64> = c["input"]["exponents"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| pow2(num(&p[0]), num(&p[1])))
        .collect();
    assert_eq!(strings(&got), c["expect"]["values"]);
}

#[test]
fn p3_log_normal_draws_and_the_twelve_outputs_each_takes() {
    let c = case("P3-lognormal");
    let i = &c["input"];
    let mut g = Words::new(num(&i["seed"])).unwrap();
    let n: usize = num(&i["count"]);
    let got: Vec<u64> = (0..n)
        .map(|_| lognormal(&mut g, num(&i["median"]), num(&i["k16"]), num(&i["cap"])))
        .collect();
    assert_eq!(strings(&got), c["expect"]["values"]);
    assert_eq!(
        g.next_u64().to_string(),
        c["expect"]["next"].as_str().unwrap()
    );
}

#[test]
fn p4_p5_a_text_s_prefix() {
    for name in ["P4-prefix-empty", "P5-prefix-cut"] {
        let c = case(name);
        let got = prefix(num(&c["input"]["seed"]), num(&c["input"]["length"])).unwrap();
        assert_eq!(
            String::from_utf8(got).unwrap(),
            c["expect"]["text"].as_str().unwrap(),
            "{name}"
        );
    }
}

/// A tool's kind's name, which capture's kind gives too.
fn kind_of(x: &pneuma_synth::generate::ToolPlan) -> &'static str {
    assert_eq!(x.kind().name(), TOOL_KINDS[x.kind]);
    TOOL_KINDS[x.kind]
}

/// A turn as the vectors give it.
fn turn_value(k: usize, i: usize, t: &pneuma_synth::generate::TurnPlan) -> Value {
    let words = |(seed, count): (u64, u64)| serde_json::json!({"seed": seed.to_string(), "count": count.to_string()});
    serde_json::json!({
        "session": format!("s{k}"),
        "turn": format!("t{i}"),
        "prompt": words(t.prompt),
        "reply": t.reply,
        "empty": t.empty,
        "length": t.length.to_string(),
        "reply_seed": t.reply_seed.to_string(),
        "display": t.display,
        "tools": t.tools.iter().map(|x| serde_json::json!({
            "kind": kind_of(x),
            "input": words(x.input),
            "output": words(x.output),
        })).collect::<Vec<_>>(),
        "slot": pneuma_log::clock::format_millis(pneuma_synth::generate::at_ms(t.slot)),
        "records": t.records.to_string(),
        "batch": t.batch,
        "closed_by_prompt": t.closed == Closed::Prompt,
    })
}

fn plan_of(c: &Value) -> Plan {
    Plan::new(num(&c["input"]["seed"]), num(&c["input"]["records"])).unwrap()
}

fn totals(p: &Plan, c: &Value) {
    let e = &c["expect"];
    assert_eq!(p.records.to_string(), e["records"].as_str().unwrap());
    assert_eq!(p.batches().to_string(), e["batches"].as_str().unwrap());
    assert_eq!(
        p.sessions.len().to_string(),
        e["sessions"].as_str().unwrap()
    );
    assert_eq!(p.turns().count().to_string(), e["turns"].as_str().unwrap());
    let shape = Shape::of_plan(p);
    assert_eq!(shape.to_value(), e["shape"]);
    let problems: Vec<Value> = shape.problems().into_iter().map(Value::from).collect();
    assert_eq!(Value::from(problems), e["problems"]);
}

#[test]
fn p6_the_2000_record_plan_turn_for_turn() {
    let c = case("P6-plan-2000");
    let p = plan_of(&c);
    totals(&p, &c);
    let e = &c["expect"];
    assert_eq!(p.setup(), e["setup"]);
    let first = e["first_turns"].as_array().unwrap();
    let got: Vec<Value> = p
        .sessions
        .iter()
        .enumerate()
        .flat_map(|(k, ts)| ts.iter().enumerate().map(move |(i, t)| turn_value(k, i, t)))
        .take(first.len())
        .collect();
    assert_eq!(&got, first);
    let periods: Vec<Value> = p
        .periods
        .iter()
        .map(|(q, n)| serde_json::json!([q.to_string(), n.to_string()]))
        .collect();
    assert_eq!(Value::from(periods), e["periods"]);
    assert_eq!(digest(&p).unwrap(), e["digest"].as_str().unwrap());
}

#[test]
fn p7_the_50000_record_plan_keeps_the_stated_shape() {
    let c = case("P7-plan-50000");
    let p = plan_of(&c);
    assert_eq!((p.seed, p.target), (SEED, RECORDS));
    totals(&p, &c);
    assert_eq!(Shape::of_plan(&p).problems(), Vec::<&str>::new());
    assert!(p.records >= RECORDS && p.records < RECORDS + 5);
}

#[test]
fn p8_p9_a_seed_of_0_or_no_records_is_refused() {
    for name in ["P8-seed-0", "P9-no-records"] {
        let c = case(name);
        let err = Plan::new(num(&c["input"]["seed"]), num(&c["input"]["records"])).unwrap_err();
        assert_eq!(err.code, c["error"].as_str().unwrap(), "{name}");
    }
    assert_eq!(Plan::new(SEED, 1 << 32).unwrap_err().code, "bad-decimal");
    let one = Plan::new(SEED, 1).unwrap();
    assert_eq!((one.sessions.len(), one.turns().count()), (1, 1));
}

#[test]
fn p10_the_bounds_are_the_reference_s() {
    let want = case("P10-bounds")["expect"]["bounds"].clone();
    let got: Vec<Value> = BOUNDS
        .iter()
        .map(|b| {
            serde_json::json!({
                "name": b.name,
                "statistic": b.num,
                "share_of": b.den.unwrap_or(""),
                "low": b.low.to_string(),
                "high": b.high.to_string(),
            })
        })
        .collect();
    assert_eq!(Value::from(got), want);
}

#[test]
fn the_2000_record_plan_is_a_prefix_of_the_50000_record_plan() {
    let small = Plan::new(SEED, CHECK_RECORDS).unwrap();
    let large = Plan::new(SEED, RECORDS).unwrap();
    let a: Vec<_> = small.turns().collect();
    let b: Vec<_> = large.turns().collect();
    let (last, before) = a.split_last().unwrap();
    assert_eq!(before, &b[..before.len()]);
    // The last turn is the one at which the records reach 2,000: the
    // session's end closes it, so its batch writes no closing prompt.
    assert_eq!(last.closed, Closed::End);
    assert_eq!(small.keys, large.keys);
    assert!(small.records >= CHECK_RECORDS && small.records < CHECK_RECORDS + 5);
}

#[test]
fn each_bound_fails_outside_its_range() {
    let good = Shape::of_plan(&Plan::new(SEED, RECORDS).unwrap());
    assert!(good.problems().is_empty());
    for b in BOUNDS {
        let set = |s: &mut Shape, v: u64| match b.num {
            "prompts" => s.prompts = v,
            "short" => s.short = v,
            "long" => s.long = v,
            "longest_session" => s.longest_session = v,
            "length_median" => s.length_median = v,
            "length_p90" => s.length_p90 = v,
            "length_p99" => s.length_p99 = v,
            "longest_reply" => s.longest_reply = v,
            "empty" => s.empty = v,
            "tool_turns" => s.tool_turns = v,
            "period_peak" => s.period_peak = v,
            other => panic!("{other}"),
        };
        let den = b.den.map_or(100, |d| {
            good.named().iter().find(|(n, _)| *n == d).unwrap().1
        });
        // The least and the most value the bound keeps, and one past each.
        let at = |hundredths: u64| (hundredths * den).div_ceil(100);
        for (v, holds) in [
            (at(b.low), true),
            (at(b.high + 1) - 1, true),
            (at(b.low).saturating_sub(1), b.low == 0),
            (at(b.high + 1), false),
        ] {
            let mut s = good.clone();
            set(&mut s, v);
            assert_eq!(b.holds(&s), holds, "{} at {v}", b.name);
            assert_eq!(s.problems().contains(&b.name), !holds, "{}", b.name);
        }
    }
    // A share of a zero denominator never holds.
    let mut s = good.clone();
    s.replies = 0;
    assert!(s.problems().contains(&"about one prompt per reply"));
}

#[test]
fn quantiles_index_from_the_bottom() {
    assert_eq!(quantile(&[], 50), 0);
    assert_eq!(quantile(&[5], 99), 5);
    let v: Vec<u64> = (1..=10).collect();
    assert_eq!(
        [0, 10, 50, 90, 99, 100].map(|p| quantile(&v, p)),
        [1, 2, 6, 10, 10, 10]
    );
}

#[test]
fn events_follow_the_plan() {
    let p = Plan::new(SEED, 400).unwrap();
    let mut readings = 0;
    for k in 0..p.sessions.len() {
        let events = p.session_events(k).unwrap();
        let turns = &p.sessions[k];
        let prompts = events
            .iter()
            .filter(|d| matches!(d.event, pneuma_capture::HookEvent::PromptSubmitted(_)))
            .count();
        assert_eq!(prompts, turns.len());
        readings += events.iter().filter(|d| d.reading.is_some()).count();
        assert!(matches!(
            events.last().unwrap().event,
            pneuma_capture::HookEvent::SessionEnded(_)
        ));
    }
    assert_eq!(readings as u64, p.batches());
    assert!(p.session_events(p.sessions.len()).unwrap().is_empty());
    // An event the plan never delivers gives no bytes to the digest.
    let tick = Delivery {
        reading: None,
        event: pneuma_capture::HookEvent::Tick(pneuma_synth::generate::at_ms(0)),
    };
    assert!(event_bytes(&tick).is_empty());
}

#[test]
fn times_before_1970_round_down() {
    let t = pneuma_synth::generate::at_ms(-1);
    assert_eq!((t.secs, t.nanos), (-1, 999_000_000));
    let t = pneuma_synth::generate::at_ms(1_500);
    assert_eq!((t.secs, t.nanos), (1, 500_000_000));
}

/// Build a small vault in-process and check it against its plan.
fn small_vault<L: Ledger>() {
    let plan = Plan::new(SEED, 120).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let out = build::<L>(&plan, dir.path(), false).unwrap();
    assert_eq!(out["vault"], out["plan"]);
    assert_eq!(
        out["written"]["records"].as_str().unwrap(),
        plan.records.to_string()
    );
    assert_eq!(
        out["written"]["batches"].as_str().unwrap(),
        plan.batches().to_string()
    );
    let answers = out["answers"].as_array().unwrap();
    assert_eq!(answers.len(), queries(&plan).unwrap().len());
    // The last reply's word is found; the unknown word abstains; 17
    // citations are refused.
    assert!(!answers[0]["hits"].as_array().unwrap().is_empty());
    assert_eq!(answers[5]["abstain"], "unknown-terms");
    assert_eq!(answers[6]["refused"][0], "cites-above-16");
    // The setup's three records and the shipped sets come before capture's.
    let head: u64 = num(&out["head"]["seq"]);
    assert!(head > plan.records);
}

#[test]
fn a_small_vault_on_mem_log_has_its_plan_s_shape() {
    small_vault::<MemLog>();
}

#[test]
fn a_small_vault_on_sqlite_log_has_its_plan_s_shape() {
    small_vault::<SqliteLog>();
}

#[test]
fn the_same_small_vault_on_both_logs_gives_the_same_output() {
    let plan = Plan::new(SEED, 60).unwrap();
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    let mem = build::<MemLog>(&plan, a.path(), false).unwrap();
    let sqlite = build::<SqliteLog>(&plan, b.path(), true).unwrap();
    assert_eq!(mem.to_string(), sqlite.to_string());
}

#[test]
fn use_facts_follow_the_last_batch_a_millisecond_apart() {
    let plan = Plan::new(SEED, 120).unwrap();
    let last = plan.last_batch();
    assert_eq!(last, plan.turns().filter(|t| t.batch).last().unwrap().slot);
    assert_eq!(plan.use_times(3), vec![last + 1, last + 2, last + 3]);
    assert!(plan.use_times(0).is_empty());
}

#[test]
fn the_query_set_takes_the_middle_whole_word_of_the_first_and_last_long_replies() {
    let plan = Plan::new(SEED, 120).unwrap();
    // Whole words: all but the last, which the cut may have shortened.
    let long: Vec<Vec<String>> = plan
        .turns()
        .filter(|t| t.reply)
        .map(|t| {
            let text = String::from_utf8(t.reply_text().unwrap()).unwrap();
            let mut words: Vec<String> = text.split(' ').map(str::to_string).collect();
            words.pop();
            words
        })
        .filter(|w| w.len() >= 3)
        .collect();
    let middle = |w: &Vec<String>| w[w.len() / 2].clone();
    let (first, last) = (middle(&long[0]), middle(long.last().unwrap()));
    // Neither middle word is its reply's first or second, so the index is
    // pinned.
    for w in [&long[0], long.last().unwrap()] {
        assert_ne!(middle(w), w[0]);
        assert_ne!(middle(w), w[1]);
    }
    let texts: Vec<Value> = queries(&plan)
        .unwrap()
        .iter()
        .map(|q| q["query"]["text"].clone())
        .collect();
    assert_eq!(texts[0], last.as_str());
    assert_eq!(texts[1], last.as_str());
    assert_eq!(texts[3], first.as_str());
    assert_eq!(texts[4], format!("{first} {last}").as_str());
    assert_eq!(texts[5], "unseen");
}

#[test]
fn an_event_that_writes_against_the_plan_is_refused() {
    let plan = Plan::new(SEED, 30).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut r = Runner::<MemLog>::with_syncs(
        &plan.scenario(queries(&plan).unwrap()).unwrap(),
        dir.path(),
        false,
    )
    .unwrap();
    // The first session's events with every reading dropped: its first
    // close writes a batch the plan did not mark. A reading pushed to both
    // clocks beforehand lets the write go through, so the runner sees the
    // batch and refuses it.
    let mut events = plan.session_events(0).unwrap();
    for d in &mut events {
        d.reading = None;
    }
    r.push_reading(pneuma_synth::generate::at_ms(plan.sessions[0][0].slot));
    let err = r.deliver(events.into_iter().map(Ok)).unwrap_err();
    assert_eq!(err.to_string(), "run: plan-mismatch");
}

#[test]
fn a_reading_the_events_leave_unread_is_refused() {
    let plan = Plan::new(SEED, 30).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut r = Runner::<MemLog>::with_syncs(
        &plan.scenario(queries(&plan).unwrap()).unwrap(),
        dir.path(),
        false,
    )
    .unwrap();
    // A session's prompt alone writes nothing, so its reading stays.
    let mut events = plan.session_events(0).unwrap();
    events.truncate(1);
    events[0].reading = Some(pneuma_synth::generate::at_ms(plan.sessions[0][0].slot));
    let err = r.deliver(events.into_iter().map(Ok)).unwrap_err();
    assert_eq!(err.to_string(), "run: plan-mismatch");
    let mut r = Runner::<MemLog>::with_syncs(
        &plan.scenario(queries(&plan).unwrap()).unwrap(),
        &dir.path().join("b"),
        false,
    )
    .unwrap();
    r.push_reading(pneuma_synth::generate::at_ms(0));
    let err = r.deliver(Vec::new()).unwrap_err();
    assert_eq!(err.to_string(), "run: clock-unread");
}

/// The binary, built by cargo for this package's tests.
fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_pneuma-synth-vault")
}

#[test]
fn the_binary_refuses_arguments_it_does_not_take() {
    // Each refused list but the first three names a small vault in a
    // folder of its own, so a binary that took it would build quickly.
    let dir = tempfile::tempdir().unwrap();
    let x = dir.path().join("x");
    let x = x.to_str().unwrap();
    for args in [
        vec![],
        vec!["--root"],
        vec!["--seed", "193"],
        vec!["--root", x, "--records", "3", "--seed", "01"],
        vec!["--root", x, "--records", "3", "--seed", ""],
        vec!["--root", x, "--records", "-1"],
        vec!["--root", x, "--records", "3", "--log", "file"],
        vec!["--root", x, "--records", "3", "--syncs", "maybe"],
        vec!["--root", x, "--records", "3", "--size", "1"],
    ] {
        let out = Command::new(binary()).args(&args).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("usage:"));
    }
    let root = dir.path().join("v");
    let out = Command::new(binary())
        .args([
            "--root",
            root.to_str().unwrap(),
            "--seed",
            "0",
            "--records",
            "10",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("bad-decimal"));
}

/// Run the binary for `records` under `root`, as a process of its own.
fn spawn(root: &Path, records: u64, log: &str) -> std::process::Child {
    Command::new(binary())
        .args([
            "--root",
            root.to_str().unwrap(),
            "--records",
            &records.to_string(),
            "--log",
            log,
            "--syncs",
            "off",
        ])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap()
}

#[test]
fn the_binary_exits_0_when_the_vault_s_shape_is_the_plan_s() {
    // A plan below 50,000 records is not held to the stated shape.
    let dir = tempfile::tempdir().unwrap();
    let out = spawn(&dir.path().join("v"), 40, "mem")
        .wait_with_output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["records"], "40");
    assert_eq!(v["vault"], v["plan"]);
    assert!(!Shape::of_plan(&Plan::new(SEED, 40).unwrap())
        .problems()
        .is_empty());
}

#[test]
fn the_binary_takes_each_log_and_each_sync_setting() {
    // SqliteLog with syncs and MemLog without give the same output.
    let dir = tempfile::tempdir().unwrap();
    let run = |name: &str, log: &str, syncs: &str| {
        let root = dir.path().join(name);
        Command::new(binary())
            .args([
                "--root",
                root.to_str().unwrap(),
                "--seed",
                "193",
                "--records",
                "12",
                "--log",
                log,
                "--syncs",
                syncs,
            ])
            .output()
            .unwrap()
    };
    let a = run("a", "sqlite", "on");
    let b = run("b", "mem", "off");
    assert_eq!(a.status.code(), Some(0));
    assert_eq!(b.status.code(), Some(0));
    assert!(!a.stdout.is_empty());
    assert_eq!(a.stdout, b.stdout);
    assert!(holds_file(&dir.path().join("a"), "log.db"));
    assert!(!holds_file(&dir.path().join("b"), "log.db"));
}

/// Whether a file named `name` lies anywhere under `dir`.
fn holds_file(dir: &Path, name: &str) -> bool {
    std::fs::read_dir(dir).unwrap().any(|e| {
        let e = e.unwrap();
        let path = e.path();
        if path.is_dir() {
            holds_file(&path, name)
        } else {
            e.file_name() == name
        }
    })
}

#[test]
fn an_output_holds_when_its_shapes_agree_and_a_large_plan_keeps_the_stated_shape() {
    let small = Plan::new(SEED, 40).unwrap();
    let large = Plan::new(SEED, RECORDS).unwrap();
    let out = |plan: &Plan, vault: Value| serde_json::json!({"plan": Shape::of_plan(plan).to_value(), "vault": vault});
    let same = |p: &Plan| Shape::of_plan(p).to_value();
    assert!(holds(&small, &out(&small, same(&small))));
    assert!(holds(&large, &out(&large, same(&large))));
    assert!(!holds(&small, &out(&small, same(&large))));
    // A plan of 50,000 records or more whose shape leaves a bound: the
    // 2,000-record plan's statistics under the 50,000-record target.
    let mut cut = Plan::new(SEED, CHECK_RECORDS).unwrap();
    cut.target = RECORDS;
    assert!(!holds(&cut, &out(&cut, same(&cut))));
    cut.target = RECORDS - 1;
    assert!(holds(&cut, &out(&cut, same(&cut))));
}

/// Foundation 5.11: two processes build the 2,000-record vault from seed
/// 193 through the real write path and answer the fixed query set, and
/// their outputs are the same bytes. A release build only: the debug fold
/// is too slow for each push (contract section 7.6, reading 25).
#[cfg(not(debug_assertions))]
#[test]
fn two_processes_build_the_2000_record_vault_byte_for_byte() {
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    let first = spawn(&a.path().join("vault"), CHECK_RECORDS, "sqlite");
    let second = spawn(&b.path().join("vault"), CHECK_RECORDS, "sqlite");
    let first = first.wait_with_output().unwrap();
    let second = second.wait_with_output().unwrap();
    assert_eq!(first.status.code(), Some(0));
    assert_eq!(second.status.code(), Some(0));
    assert!(first.stdout == second.stdout, "the two outputs differ");
    let v: Value = serde_json::from_slice(&first.stdout).unwrap();
    let plan = Plan::new(SEED, CHECK_RECORDS).unwrap();
    assert_eq!(v["seed"], SEED.to_string());
    assert_eq!(v["records"], CHECK_RECORDS.to_string());
    assert_eq!(v["plan"], Shape::of_plan(&plan).to_value());
    assert_eq!(v["vault"], v["plan"]);
    assert_eq!(v["written"]["records"], plan.records.to_string());
    assert_eq!(v["answers"].as_array().unwrap().len(), 7);
}

/// Foundation 5.11 and RULE-09-04: each push runs only the 2,000-record
/// check. No workflow that a push or a pull request starts runs the
/// generator's binary, which alone builds the 50,000-record vault, or a
/// test marked ignored; and the `rust` job runs the workspace's tests in a
/// release build, where the 2,000-record check runs.
#[test]
fn each_push_runs_only_the_2000_record_check() {
    const REVIEW_FILTER: &str =
        "timing::measures::snapshot_tests::snapshot_recall_matches_rebuild_at_50000_records";
    const REVIEW_TRIGGER: &str =
        "if: github.event_name == 'workflow_dispatch' && inputs.snapshot_recall";
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut on_push = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        let triggers: Vec<&str> = text
            .lines()
            .skip_while(|l| !l.starts_with("on:"))
            .skip(1)
            .take_while(|l| l.starts_with(' ') || l.is_empty())
            .filter(|l| l.starts_with("  ") && !l.starts_with("   "))
            .map(str::trim)
            .collect();
        let pushed = triggers
            .iter()
            .any(|t| *t == "push:" || *t == "pull_request:")
            || text.contains("on: [push")
            || text.contains("on: push");
        if !pushed {
            continue;
        }
        on_push += 1;
        assert!(
            !text.contains("pneuma-synth-vault"),
            "{} runs the generator on a push",
            path.display()
        );
        let mut job = "";
        for line in text.lines() {
            if line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':') {
                job = line.trim_end_matches(':').trim();
            }
            if !line.contains("--ignored") && !line.contains("--include-ignored") {
                continue;
            }
            if job == "snapshot-recall" && path.file_name().is_some_and(|name| name == "ci.yml") {
                assert!(line.trim().ends_with(&format!(
                    "-p pneuma-synth --lib {REVIEW_FILTER} -- --ignored --exact"
                )));
                continue;
            }
            assert!(
                line.contains(" -p ")
                    && !line.contains("pneuma-synth")
                    && !line.contains("--workspace"),
                "{} runs this package's ignored tests on a push: {line}",
                path.display()
            );
        }
    }
    assert!(on_push >= 1);
    let ci = std::fs::read_to_string(dir.join("ci.yml"))
        .unwrap()
        .replace("\r\n", "\n");
    let (_, review) = ci.split_once("\n  snapshot-recall:\n").unwrap();
    let review: Vec<_> = review
        .lines()
        .take_while(|line| line.starts_with("    "))
        .collect();
    assert!(review.contains(&format!("    {REVIEW_TRIGGER}").as_str()));
    assert!(review.iter().any(|line| line.contains(REVIEW_FILTER)));
    let rust = ci.split("\n  rust:\n").nth(1).unwrap();
    let rust = rust.split("\n  stable:\n").next().unwrap();
    assert!(rust.contains("cargo test --workspace --locked --release"));
    // The 2,000-record check is a test of this package, built in release.
    assert!(include_str!("generated.rs").contains(
        "#[cfg(not(debug_assertions))]\n#[test]\nfn two_processes_build_the_2000_record_vault_byte_for_byte"
    ));
}
