//! Whole runs over a repository folder (`docs/contracts/scan.md`, sections
//! 7 and 8): the removal seam, unused allow entries, the files a run reads,
//! the binary's output and exit status, and the repository itself.

// Runs the scan's binary and Git, which the library's tests need here.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

mod common;

use std::process::{Command, Stdio};

use common::{config, terms, what, Fixture};
use pneuma_scan::{digest, files, run, run_checks, run_without, Check, Input, NAMES};

/// A term that is not ordinary and no alias may follow.
fn term() -> String {
    terms()
        .into_iter()
        .find(|(t, o)| !o && !config().lexicon.term(t).is_some_and(|t| t.begins_alias()))
        .map(|(t, _)| t)
        .expect("a term")
}

/// A fixture whose names list holds the digest of a synthetic word, with a
/// file holding a term, a file holding that word, and a message holding
/// the term.
fn planted() -> (Fixture, String) {
    let f = Fixture::with_lists("");
    let hex: String = digest("zorblax")
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    f.write(NAMES, format!("sha256 = [\"{hex}\"]\n").as_bytes());
    let t = term();
    f.write("docs/a.md", format!("Text.\n\nIt names {t}.\n").as_bytes());
    f.write("docs/b.md", b"Made by zorblax.\n");
    (f, format!("area: a subject\n\nIt names {t}.\n"))
}

fn summary(findings: &[pneuma_scan::Finding]) -> Vec<String> {
    findings.iter().map(ToString::to_string).collect()
}

#[test]
fn s28_each_check_finds_its_own_plant() {
    let (f, message) = planted();
    let t = term();
    let input = Input {
        root: &f.root,
        messages: Some(&message),
    };
    let leak = format!("docs/a.md:3: {t}");
    let all = summary(&run(input).expect("a run"));
    assert_eq!(all.len(), 3, "{all:?}");
    assert_eq!(all[0], leak);
    assert!(all[1].starts_with("docs/b.md:1: model name "), "{all:?}");
    assert_eq!(all[2], format!("commit 1:3: {t}"));
    // Removing each check removes its finding and only its finding.
    for (check, gone) in [(Check::Leak, 0), (Check::Names, 1), (Check::Commits, 2)] {
        let without = summary(&run_without(check, input).expect("a run"));
        let mut want = all.clone();
        want.remove(gone);
        assert_eq!(without, want, "without {check}");
    }
    assert_eq!(Check::ALL.len(), 3);
    for check in Check::ALL {
        assert_eq!(check.to_string(), check.code());
    }
    let codes: Vec<&str> = Check::ALL.iter().map(|c| c.code()).collect();
    assert_eq!(codes, ["leak", "names", "commits"]);
    // No messages: nothing for the commit check to read.
    let no_messages = Input {
        root: &f.root,
        messages: None,
    };
    assert_eq!(run(no_messages).expect("a run").len(), 2);
    assert!(run_checks(&[], input).expect("a run").is_empty());
}

#[test]
fn s17_an_unused_allow_entry_fails() {
    let t = term();
    let allow = "# Two entries.\n\n[[allow]]\npath = \"docs/a.md\"\nline = \"It names\"\nreason = \"A fixture.\"\n\n[[allow]]\npath = \"docs/a.md\"\nline = \"No such line\"\nreason = \"A fixture.\"\n";
    let f = Fixture::with_lists(allow);
    f.write("docs/a.md", format!("It names {t}.\n").as_bytes());
    let input = Input {
        root: &f.root,
        messages: None,
    };
    let found = summary(&run(input).expect("a run"));
    assert_eq!(found, ["scan/allow.toml:8: unused allow entry"]);
    // Only the leak check can tell an entry is unused.
    assert!(run_without(Check::Leak, input).expect("a run").is_empty());
}

#[test]
fn s27_a_run_reports_a_file_that_is_not_utf8_once() {
    let f = Fixture::with_lists("");
    f.write("docs/bad.md", b"bad \xff byte\n");
    let input = Input {
        root: &f.root,
        messages: None,
    };
    assert_eq!(
        summary(&run(input).expect("a run")),
        ["docs/bad.md:0: not UTF-8"]
    );
    assert_eq!(
        summary(&run_without(Check::Leak, input).expect("a run")),
        ["docs/bad.md:0: not UTF-8"]
    );
}

#[test]
fn s3_a_run_with_no_lexicon_fails() {
    let f = Fixture::with_lists("");
    f.write(
        pneuma_scan::DESIGN,
        b"# A design\n\n## 2. Words we use\n\nNo table.\n",
    );
    let input = Input {
        root: &f.root,
        messages: None,
    };
    assert_eq!(run(input), Err(pneuma_scan::ScanError::EmptyLexicon));
    let empty = Fixture::empty();
    let input = Input {
        root: &empty.root,
        messages: None,
    };
    assert_eq!(
        run(input),
        Err(pneuma_scan::ScanError::Read {
            path: pneuma_scan::DESIGN.to_owned()
        })
    );
}

#[test]
fn s32_a_folder_lists_its_files_but_hidden_ones_and_target() {
    let f = Fixture::empty();
    for path in [
        "b.md",
        "a/c.rs",
        ".hidden/x.md",
        ".dot",
        "target/x.md",
        "a/target/y.md",
        "a/.z",
    ] {
        f.write(path, b"x\n");
    }
    assert_eq!(files(&f.root).expect("files"), ["a/c.rs", "b.md"]);
    let missing = f.root.join("missing");
    assert!(matches!(
        files(&missing),
        Err(pneuma_scan::ScanError::Read { .. })
    ));
}

#[test]
fn s32_a_checkout_lists_tracked_and_unignored_files() {
    let f = Fixture::empty();
    let git = |args: &[&str]| {
        Command::new("git")
            .arg("-C")
            .arg(&f.root)
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    };
    if !git(&["init", "-q"]) {
        // No Git here: the folder case above still covers the walk.
        return;
    }
    f.write(".gitignore", b"ignored/\n");
    f.write("tracked.md", b"x\n");
    f.write("gone.md", b"x\n");
    f.write("new.md", b"x\n");
    f.write("ignored/x.md", b"x\n");
    f.write("target/t.md", b"x\n");
    assert!(git(&["add", "tracked.md", "gone.md", ".gitignore"]));
    std::fs::remove_file(f.root.join("gone.md")).expect("a removal");
    assert_eq!(
        files(&f.root).expect("files"),
        [".gitignore", "new.md", "target/t.md", "tracked.md"]
    );
}

/// The scan's binary on `root`, with `stdin`: its status code and its
/// standard error.
fn binary(root: &std::path::Path, args: &[&str], stdin: &str) -> (i32, String) {
    use std::io::Write;
    let mut child = Command::new(env!("CARGO_BIN_EXE_pneuma-scan"))
        .arg("--root")
        .arg(root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs");
    let mut input = child.stdin.take().expect("its standard input");
    input.write_all(stdin.as_bytes()).expect("input written");
    drop(input);
    let out = child.wait_with_output().expect("the binary finishes");
    assert!(out.stdout.is_empty(), "nothing on standard output");
    (
        out.status.code().expect("an exit code"),
        String::from_utf8(out.stderr).expect("UTF-8 output"),
    )
}

#[test]
fn s31_the_binary_prints_path_line_and_term_only() {
    let (f, message) = planted();
    let t = term();
    let (code, err) = binary(&f.root, &["leak"], "");
    assert_eq!(code, 1);
    let lines: Vec<&str> = err.lines().collect();
    assert_eq!(lines.len(), 3, "{err}");
    assert_eq!(lines[0], format!("docs/a.md:3: {t}"));
    assert!(lines[1].starts_with("docs/b.md:1: model name "));
    assert!(!err.contains("zorblax") && !err.contains("It names"));
    assert_eq!(lines[2], "pneuma-scan leak: 2 findings");
    let (code, err) = binary(&f.root, &["commits"], &message);
    assert_eq!(
        (code, err.as_str()),
        (
            1,
            &*format!("commit 1:3: {t}\npneuma-scan commits: 1 findings\n")
        )
    );
    let (code, err) = binary(&f.root, &["commits"], "area: a clean subject\n");
    assert_eq!(
        (code, err.as_str()),
        (0, "pneuma-scan commits: no findings\n")
    );
}

#[test]
fn s31_the_binary_refuses_bad_use_and_bad_lists() {
    let (f, _) = planted();
    for args in [
        &[][..],
        &["nothing"],
        &["leak", "commits"],
        &["--root"],
        &["leak", "extra"],
    ] {
        let (code, err) = binary(&f.root, args, "");
        assert_eq!(
            (code, err.as_str()),
            (2, "usage: pneuma-scan [--root DIR] leak | commits\n"),
            "{args:?}"
        );
    }
    f.write(NAMES, b"sha256 = []\n");
    let (code, err) = binary(&f.root, &["leak"], "");
    assert_eq!(
        (code, err.as_str()),
        (
            2,
            "pneuma-scan leak: empty-names: scan/names.toml lists no digest\n"
        )
    );
}

#[test]
fn s31_the_binary_needs_text_on_standard_input() {
    let (f, _) = planted();
    use std::io::Write;
    let mut child = Command::new(env!("CARGO_BIN_EXE_pneuma-scan"))
        .args(["--root", f.root.to_str().expect("a UTF-8 path"), "commits"])
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs");
    child
        .stdin
        .take()
        .expect("its standard input")
        .write_all(b"bad \xff\n")
        .expect("input written");
    let out = child.wait_with_output().expect("the binary finishes");
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "pneuma-scan commits: standard input is not UTF-8 text\n"
    );
}

#[test]
fn s30_the_repository_passes() {
    let root = common::root();
    let found = run(Input {
        root: &root,
        messages: None,
    })
    .expect("the repository's run");
    assert_eq!(summary(&found), Vec::<String>::new());
    let (code, err) = binary(&root, &["leak"], "");
    assert_eq!((code, err.as_str()), (0, "pneuma-scan leak: no findings\n"));
    assert!(what(&found).is_empty());
}
