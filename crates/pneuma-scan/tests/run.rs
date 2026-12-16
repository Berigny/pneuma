//! Whole runs over a repository folder (`docs/contracts/scan.md`, sections
//! 7 and 8): the removal seam, unused allow entries, kept files, the files
//! a run reads,
//! the binary's output and exit status, and the repository itself.

// Runs the scan's binary and Git, which the library's tests need here.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

mod common;

use std::process::{Command, Stdio};

use common::{config, stand_in, terms, what, Fixture};
use pneuma_scan::{
    digest, files, run, run_checks, run_without, CargoCommand, Check, Input, ScanError, KEPT, NAMES,
};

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

/// The fixture of `planted`, made a Cargo workspace with a plant for each
/// of the other five checks: a pure crate whose root names std's file
/// module, a crate that names SQLite as a dependency, a table of words
/// mapped to lattice primes, an unmarked removal, and a rule set whose rule
/// reads a predicate it does not declare. Its lockfile is written, so Cargo
/// runs with `--locked`.
fn planted_all() -> (Fixture, String) {
    let (f, message) = planted();
    let roots = "#![deny(clippy::float_arithmetic, clippy::disallowed_methods, clippy::disallowed_types, clippy::print_stderr)]\n";
    f.workspace(
        &[
            ("pneuma-lattice", ""),
            (
                "pneuma-vault",
                &format!("[dependencies]\n{}\n", stand_in("rusqlite", "")),
            ),
        ],
        &[("rusqlite", "0.43.0", "")],
    );
    f.write(
        "crates/pneuma-vault/src/lib.rs",
        b"#![deny(clippy::float_arithmetic)]\n",
    );
    f.write("crates/pneuma-lattice/clippy.toml", b"");
    f.write(
        "crates/pneuma-lattice/src/lib.rs",
        format!("{roots}pub use std::fs;\n").as_bytes(),
    );
    f.write(
        "data/words.json",
        b"{\"north\": 2, \"south\": 3, \"east\": 5}\n",
    );
    f.write(
        "tools/clean.rs",
        b"fn clean(p: &str) {\n    let _ = std::fs::remove_file(p);\n}\n",
    );
    f.write("rules/place.toml", changed_place().as_bytes());
    let lock = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args(["generate-lockfile", "--offline", "--quiet"])
        .current_dir(&f.root)
        .status()
        .expect("cargo runs");
    assert!(lock.success());
    (f, message)
}

/// The place set with a limit moved by one: it passes the checker, but
/// its hash is not the one `pneuma-decide` compiles in.
fn changed_place() -> String {
    let place = pneuma_decide::TEXTS[0];
    let changed = place.replace("max_held = ", "max_held = 1");
    assert_ne!(changed, place);
    changed
}

/// The rules check's finding on it.
const RULES_FOUND: &str = "rules/place.toml:0: hash not the one pneuma-decide compiles in";

#[test]
fn s28_each_check_finds_its_own_plant() {
    let (f, message) = planted_all();
    let t = term();
    let cargo = CargoCommand::new(&f.root, &["--locked", "--offline"]);
    let input = Input {
        root: &f.root,
        messages: Some(&message),
        cargo: Some(&cargo),
    };
    let all = summary(&run(input).expect("a run"));
    assert_eq!(all.len(), 8, "{all:?}");
    let want = [
        (
            Check::Purity,
            "crates/pneuma-lattice/src/lib.rs:2: std::fs".to_owned(),
        ),
        (
            Check::Primes,
            "data/words.json:1: words mapped to lattice primes".to_owned(),
        ),
        (Check::Leak, format!("docs/a.md:3: {t}")),
        (Check::Names, "docs/b.md:1: model name ".to_owned()),
        (Check::Rules, RULES_FOUND.to_owned()),
        (
            Check::Deletes,
            "tools/clean.rs:2: remove_file without DELETE-OK".to_owned(),
        ),
        (
            Check::Deps,
            "crates/pneuma-vault/Cargo.toml:0: rusqlite as a dependency".to_owned(),
        ),
        (Check::Commits, format!("commit 1:3: {t}")),
    ];
    for (found, (check, line)) in all.iter().zip(&want) {
        assert!(found.starts_with(line.as_str()), "{check}: {found}");
    }
    // Removing each check removes its finding and only its finding.
    for (gone, (check, _)) in want.iter().enumerate() {
        let without = summary(&run_without(*check, input).expect("a run"));
        let mut rest = all.clone();
        rest.remove(gone);
        assert_eq!(without, rest, "without {check}");
    }
    assert_eq!(Check::ALL.len(), 8);
    for check in Check::ALL {
        assert_eq!(check.to_string(), check.code());
        assert!(want.iter().any(|(c, _)| *c == check));
    }
    let codes: Vec<&str> = Check::ALL.iter().map(|c| c.code()).collect();
    assert_eq!(
        codes,
        ["leak", "names", "commits", "primes", "deps", "purity", "deletes", "rules"]
    );
    // No messages: nothing for the commit check to read. No Cargo: nothing
    // for the dependency check, nor for the purity check's trees.
    let no_messages = Input {
        messages: None,
        ..input
    };
    assert_eq!(summary(&run(no_messages).expect("a run")), all[..7]);
    let no_cargo = Input {
        cargo: None,
        ..input
    };
    assert_eq!(summary(&run(no_cargo).expect("a run")), {
        let mut v = all.clone();
        v.remove(6);
        v
    });
    assert!(run_checks(&[], input).expect("a run").is_empty());
    // Each check alone finds its own plant only.
    for (k, (check, _)) in want.iter().enumerate() {
        assert_eq!(
            summary(&run_checks(&[*check], input).expect("a run")),
            all[k..=k],
            "{check} alone"
        );
    }
}

#[test]
fn s28_the_purity_check_reads_trees_only_through_cargo() {
    let (f, _) = planted_all();
    f.write(
        "crates/pneuma-lattice/Cargo.toml",
        format!(
            "[package]\nname = \"pneuma-lattice\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{}\n",
            stand_in("rusqlite", "")
        )
        .as_bytes(),
    );
    f.write("crates/pneuma-lattice/src/lib.rs", b"#![deny(clippy::float_arithmetic, clippy::disallowed_methods, clippy::disallowed_types, clippy::print_stderr)]\n");
    let cargo = CargoCommand::new(&f.root, &["--offline"]);
    let input = Input {
        root: &f.root,
        messages: None,
        cargo: Some(&cargo),
    };
    assert_eq!(
        summary(&run_checks(&[Check::Purity], input).expect("a run")),
        ["crates/pneuma-lattice/Cargo.toml:0: rusqlite in cargo tree -e normal"]
    );
    let input = Input {
        cargo: None,
        ..input
    };
    assert!(run_checks(&[Check::Purity], input)
        .expect("a run")
        .is_empty());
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
        cargo: None,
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
        cargo: None,
    };
    assert_eq!(
        summary(&run(input).expect("a run")),
        ["docs/bad.md:0: not UTF-8"]
    );
    assert_eq!(
        summary(&run_without(Check::Leak, input).expect("a run")),
        ["docs/bad.md:0: not UTF-8"]
    );
    // The checks that read only Rust or data files report only those.
    f.write("src/bad.rs", b"bad \xff byte\n");
    f.write("data/bad.csv", b"bad \xff byte\n");
    for (checks, want) in [
        (&[Check::Deletes][..], &["src/bad.rs:0: not UTF-8"][..]),
        (&[Check::Purity], &["src/bad.rs:0: not UTF-8"]),
        (&[Check::Primes], &["data/bad.csv:0: not UTF-8"]),
    ] {
        assert_eq!(
            summary(&run_checks(checks, input).expect("a run")),
            want,
            "{checks:?}"
        );
    }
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
        cargo: None,
    };
    assert_eq!(run(input), Err(pneuma_scan::ScanError::EmptyLexicon));
    let empty = Fixture::empty();
    let input = Input {
        root: &empty.root,
        messages: None,
        cargo: None,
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
        &["deps", "purity"],
        &["Primes"],
    ] {
        let (code, err) = binary(&f.root, args, "");
        assert_eq!(
            (code, err.as_str()),
            (
                2,
                "usage: pneuma-scan [--root DIR] leak | commits | primes | deps | purity | deletes | rules\n"
            ),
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
fn s31_the_binary_runs_each_new_check_on_its_own() {
    let (f, _) = planted_all();
    for (command, line) in [
        (
            "primes",
            "data/words.json:1: words mapped to lattice primes",
        ),
        (
            "deps",
            "crates/pneuma-vault/Cargo.toml:0: rusqlite as a dependency",
        ),
        ("purity", "crates/pneuma-lattice/src/lib.rs:2: std::fs"),
        ("deletes", "tools/clean.rs:2: remove_file without DELETE-OK"),
        ("rules", RULES_FOUND),
    ] {
        let (code, err) = binary(&f.root, &[command], "");
        assert_eq!(
            (code, err),
            (1, format!("{line}\npneuma-scan {command}: 1 findings\n"))
        );
    }
    // Cargo runs with --locked: a manifest the lockfile does not match is
    // an error, as is a folder Cargo cannot run in. (An empty folder here
    // would not do: Cargo would find the repository's own workspace above
    // it.)
    f.write(
        "crates/pneuma-vault/Cargo.toml",
        b"[package]\nname = \"pneuma-vault\"\nversion = \"0.2.0\"\nedition = \"2021\"\n",
    );
    let empty = Fixture::empty();
    let missing = empty.root.join("missing");
    for (root, command, cargo) in [
        (&f.root, "deps", "metadata"),
        (&f.root, "purity", "tree"),
        (&missing, "deps", "metadata"),
    ] {
        let (code, err) = binary(root, &[command], "");
        assert_eq!(code, 2, "{err}");
        // Cargo's own message, if any, comes first.
        let last = format!(
            "pneuma-scan {command}: cargo: cargo {cargo} failed or gave output the scan cannot read\n"
        );
        assert!(err.ends_with(&last), "{err}");
    }
    // With no pure crate, the purity check asks Cargo nothing.
    for command in ["primes", "deletes", "purity", "rules"] {
        let (code, err) = binary(&empty.root, &[command], "");
        assert_eq!(
            (code, err),
            (0, format!("pneuma-scan {command}: no findings\n"))
        );
    }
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
    let cargo = CargoCommand::new(&root, &["--locked"]);
    let found = run(Input {
        root: &root,
        messages: None,
        cargo: Some(&cargo),
    })
    .expect("the repository's run");
    assert_eq!(summary(&found), Vec::<String>::new());
    for command in ["leak", "primes", "deps", "purity", "deletes", "rules"] {
        let (code, err) = binary(&root, &[command], "");
        assert_eq!(
            (code, err),
            (0, format!("pneuma-scan {command}: no findings\n"))
        );
    }
    assert!(what(&found).is_empty());
}

/// `scan/kept.toml` with one entry for each of `files`, at the SHA-256 of
/// its bytes.
fn keep(f: &Fixture, files: &[(&str, &[u8])]) {
    use sha2::{Digest, Sha256};
    let mut list = String::from("# Kept files.\n");
    for (path, bytes) in files {
        let hex: String = Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        list.push_str(&format!(
            "\n[[kept]]\npath = \"{path}\"\nsha256 = \"{hex}\"\nreason = \"A fixture.\"\n"
        ));
    }
    f.write(KEPT, list.as_bytes());
}

#[test]
fn s61_a_kept_file_passes_its_name_and_encoding_at_its_bytes_only() {
    // An ordinary word, as the store's field is: it fails in a path and a
    // JSON key, and passes in the kept list's values.
    let t = terms()
        .into_iter()
        .find(|(t, o)| *o && t.chars().all(|c| c.is_ascii_lowercase()))
        .map(|(t, _)| t)
        .expect("an ordinary word");
    let f = Fixture::with_lists("");
    // A path holding the word, bytes that are not UTF-8, JSON that does
    // not parse, and a key that is the word.
    let named = format!("zz/{t}/case.json");
    let raw: &[u8] = b"{\"a\": \"\xff\"}\n";
    let broken: &[u8] = b"{\"a\": \n";
    let line = format!("{{\"{t}\": 1}}\n");
    f.write(&named, b"{}\n");
    f.write("data/raw.json", raw);
    f.write("data/broken.json", broken);
    f.write("data/line.json", line.as_bytes());
    let input = Input {
        root: &f.root,
        messages: None,
        cargo: None,
    };
    let checks = [Check::Leak, Check::Names, Check::Primes];
    let before = summary(&run_checks(&checks, input).expect("a run"));
    assert_eq!(
        before,
        [
            "data/broken.json:2: not JSON".to_owned(),
            format!("data/line.json:1: {t}"),
            "data/raw.json:0: not UTF-8".to_owned(),
            format!("{named}:0: {t}"),
        ]
    );
    // Kept at their bytes: the name and encoding pass, the line does not.
    keep(
        &f,
        &[
            (&named, b"{}\n"),
            ("data/raw.json", raw),
            ("data/broken.json", broken),
            ("data/line.json", line.as_bytes()),
        ],
    );
    assert_eq!(
        summary(&run_checks(&checks, input).expect("a run")),
        [format!("data/line.json:1: {t}")]
    );
    // Each check alone passes what it would have reported.
    for check in checks {
        let found = summary(&run_checks(&[check], input).expect("a run"));
        assert!(
            found.iter().all(|f| f == &format!("data/line.json:1: {t}")),
            "{check}: {found:?}"
        );
    }
    // At other bytes, a kept file is a finding and passes nothing.
    f.write("data/raw.json", b"{\"a\": \"\xfe\"}\n");
    assert_eq!(
        summary(&run_checks(&checks, input).expect("a run")),
        [
            format!("data/line.json:1: {t}"),
            "data/raw.json:0: not UTF-8".to_owned(),
            "data/raw.json:0: not as kept".to_owned(),
        ]
    );
    // An entry whose file is not there is unused; other checks read no
    // kept list.
    f.write("data/raw.json", raw);
    std::fs::remove_file(f.root.join("data/broken.json")).expect("a fixture file");
    assert_eq!(
        summary(&run_checks(&checks, input).expect("a run")),
        [
            format!("data/line.json:1: {t}"),
            format!("{KEPT}:13: unused kept entry"),
        ]
    );
    assert!(run_checks(&[Check::Deletes, Check::Purity], input)
        .expect("a run")
        .is_empty());
    // A kept list that does not load stops the run; none at all keeps
    // nothing.
    f.write(KEPT, b"[[kept]]\npath = \"a\"\n");
    assert!(run_checks(&checks, input).is_err());
    std::fs::remove_file(f.root.join(KEPT)).expect("the list");
    // One that cannot be read, a folder in its place, stops it too.
    std::fs::create_dir(f.root.join(KEPT)).expect("a folder");
    assert_eq!(
        run_checks(&checks, input).err(),
        Some(ScanError::Read {
            path: KEPT.to_owned()
        })
    );
    std::fs::remove_dir(f.root.join(KEPT)).expect("the folder");
    assert_eq!(
        summary(&run_checks(&checks, input).expect("a run")),
        [
            format!("data/line.json:1: {t}"),
            "data/raw.json:0: not UTF-8".to_owned(),
            format!("{named}:0: {t}"),
        ]
    );
}
