//! The delete guard (`docs/contracts/scan.md`, section 12): only the
//! vault's erasure module and its orphan sweep remove files; elsewhere,
//! outside tests, a removal carries `DELETE-OK(<reason>)` on its line.

mod common;

use common::Fixture;
use pneuma_scan::{deletes, run_checks, Check, Input, MARK, OWNERS, REMOVALS};

fn found(path: &str, text: &str) -> Vec<String> {
    deletes(path, text)
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn s52_an_unmarked_removal_fails() {
    for name in REMOVALS {
        for text in [
            format!("fn f(p: &Path) {{\n    std::fs::{name}(p).ok();\n}}\n"),
            format!("use std::fs::{name};\n"),
            format!("fn f(p: &Path) {{\n    fs::{name}(p)?;\n}}\n"),
            format!("fn f(p: &Path) {{\n    let r = {name};\n    tokio_like::{name}(p);\n}}\n"),
        ] {
            let lines: Vec<String> = found("crates/a/src/lib.rs", &text);
            assert!(!lines.is_empty(), "{text}");
            for l in &lines {
                assert!(l.ends_with(&format!(": {name} without DELETE-OK")), "{l}");
            }
        }
    }
    assert_eq!(
        found(
            "src/a.rs",
            "fn f() {\n    // Tidy up.\n    std::fs::remove_file(\"x\").ok();\n}\n"
        ),
        ["src/a.rs:3: remove_file without DELETE-OK"]
    );
    assert_eq!(
        found(
            "src/a.rs",
            "fn f() {\n    std::fs::remove_dir(\"x\").ok(); std::fs::remove_dir_all(\"y\").ok();\n}\n"
        ),
        [
            "src/a.rs:2: remove_dir without DELETE-OK",
            "src/a.rs:2: remove_dir_all without DELETE-OK",
        ]
    );
    assert_eq!(REMOVALS, ["remove_file", "remove_dir", "remove_dir_all"]);
}

#[test]
fn s53_a_mark_with_a_reason_on_the_line_passes() {
    let marked = "fn f() {\n    std::fs::remove_file(\"x\").ok(); // DELETE-OK(a scratch file this function made)\n}\n";
    assert!(found("src/a.rs", marked).is_empty());
    let before = "fn f() {\n    /* DELETE-OK(scratch) */ std::fs::remove_file(\"x\").ok();\n}\n";
    assert!(found("src/a.rs", before).is_empty());
    for text in [
        // No reason, a blank one, an unclosed one, another spelling.
        "std::fs::remove_file(\"x\").ok(); // DELETE-OK()\n",
        "std::fs::remove_file(\"x\").ok(); // DELETE-OK(   )\n",
        "std::fs::remove_file(\"x\").ok(); // DELETE-OK(scratch\n",
        "std::fs::remove_file(\"x\").ok(); // DELETE-OK\n",
        "std::fs::remove_file(\"x\").ok(); // delete-ok(scratch)\n",
        "std::fs::remove_file(\"x\").ok(); // DELETE_OK(scratch)\n",
        "std::fs::remove_file(\"x\").ok(); // DELETE-OK (scratch)\n",
        // The mark on another line.
        "// DELETE-OK(scratch)\nstd::fs::remove_file(\"x\").ok();\n",
        "std::fs::remove_file(\"x\").ok();\n// DELETE-OK(scratch)\n",
        "std::fs::remove_file(\n    \"x\", // DELETE-OK(scratch)\n);\n",
    ] {
        assert_eq!(found("src/a.rs", text).len(), 1, "{text}");
    }
    // A mark that opens before the call and closes after it is no mark.
    let around = "/* DELETE-OK( */ std::fs::remove_file(\"x\").ok(); // )\n";
    assert_eq!(found("src/a.rs", around).len(), 1);
    // One mark with a reason on the line passes every removal on it.
    let two = "std::fs::remove_file(\"x\").ok(); std::fs::remove_dir(\"y\").ok(); // DELETE-OK() DELETE-OK(scratch)\n";
    assert!(found("src/a.rs", two).is_empty());
    assert_eq!(MARK, "DELETE-OK(");
}

#[test]
fn s54_comments_strings_and_tests_are_not_removals() {
    for text in [
        "// std::fs::remove_file(\"x\")\nfn f() {}\n",
        "/* remove_dir_all */\nfn f() {}\n",
        "/// Calls `remove_file`.\nfn f() {}\n",
        "const S: &str = \"remove_file\";\n",
        "const S: &str = r#\"remove_dir(\"x\")\"#;\n",
        "fn remove_files() {}\nfn my_remove_dir() {}\n",
        "#[test]\nfn t() {\n    std::fs::remove_file(\"x\").ok();\n}\n",
        "#[cfg(test)]\nmod tests {\n    fn t() {\n        std::fs::remove_dir_all(\"x\").ok();\n    }\n}\n",
        "#[cfg(test)]\nuse std::fs::remove_file;\n",
        "#[cfg(test)]\nfn helper(v: [u8; 2]) {\n    std::fs::remove_file(\"x\").ok();\n}\n",
        "#![cfg(test)]\nfn t() {\n    std::fs::remove_file(\"x\").ok();\n}\n",
    ] {
        assert!(found("src/a.rs", text).is_empty(), "{text}");
    }
    // Code after a test item is read; other attributes do not exempt.
    let after =
        "#[cfg(test)]\nmod tests {}\n\nfn f() {\n    std::fs::remove_file(\"x\").ok();\n}\n";
    assert_eq!(
        found("src/a.rs", after),
        ["src/a.rs:5: remove_file without DELETE-OK"]
    );
    let after_use =
        "#[cfg(test)]\nuse std::fs::remove_dir;\nfn f() { std::fs::remove_file(\"x\").ok(); }\n";
    assert_eq!(
        found("src/a.rs", after_use),
        ["src/a.rs:3: remove_file without DELETE-OK"]
    );
    for attr in [
        "#[cfg(not(test))]",
        "#[cfg(any(test, unix))]",
        "#[cfg(feature = \"test\")]",
        "#[inline]",
        "#[tests]",
    ] {
        let text = format!("{attr}\nfn f() {{\n    std::fs::remove_file(\"x\").ok();\n}}\n");
        assert_eq!(
            found("src/a.rs", &text),
            ["src/a.rs:3: remove_file without DELETE-OK"],
            "{attr}"
        );
    }
    // A test item ends at its body or its `;` outside brackets: a body
    // inside a type, a `;` inside a return type and a later item's
    // parentheses do not end it, or stretch it.
    let later =
        "#[cfg(test)]\nfn helper(x: u8) {}\nfn f() {\n    std::fs::remove_file(\"x\").ok();\n}\n";
    assert_eq!(
        found("src/a.rs", later),
        ["src/a.rs:4: remove_file without DELETE-OK"]
    );
    for text in [
        "#[cfg(test)]\nconst X: [u8; { 2 }] = { std::fs::remove_file(\"x\").ok(); [0; 2] };\n",
        "#[test]\nfn t(x: u8) -> [u8; 2] {\n    std::fs::remove_file(\"x\").ok();\n    [x; 2]\n}\n",
    ] {
        assert!(found("src/a.rs", text).is_empty(), "{text}");
    }
    // A file may end in an attribute that is not closed.
    for text in ["fn f() {}\n#[", "fn f() {}\n#![", "#[test"] {
        assert!(found("src/a.rs", text).is_empty(), "{text}");
    }
    // An unclosed test item runs to the end.
    assert!(found(
        "src/a.rs",
        "#[test]\nfn t() {\n    std::fs::remove_file(\"x\")"
    )
    .is_empty());
}

#[test]
fn s55_the_owners_tests_and_other_files_are_not_read() {
    let text = "fn f() {\n    std::fs::remove_file(\"x\").ok();\n}\n";
    for path in [
        "crates/pneuma-vault/src/erasure.rs",
        "crates/pneuma-vault/src/erasure/blob.rs",
        "crates/pneuma-vault/src/sweep.rs",
        "crates/pneuma-vault/src/sweep/orphans.rs",
        "crates/pneuma-vault/tests/erasure.rs",
        "crates/pneuma-scan/tests/common/mod.rs",
        "crates/pneuma-store/benches/write.rs",
        "tests/end.rs",
        "tools/clean.py",
        "web/clean.js",
        "docs/a.md",
        "src/a.rs.txt",
    ] {
        assert!(found(path, text).is_empty(), "{path}");
    }
    for path in [
        "crates/pneuma-vault/src/erasures.rs",
        "crates/pneuma-vault/src/erasure_log.rs",
        "crates/pneuma-vault/src/sweeper/x.rs",
        "crates/pneuma-vault/src/lib.rs",
        "crates/pneuma-other/src/erasure.rs",
        "crates/pneuma-vault/src/testsuite.rs",
        "build.rs",
    ] {
        assert_eq!(found(path, text).len(), 1, "{path}");
    }
    assert_eq!(
        OWNERS,
        [
            "crates/pneuma-vault/src/erasure",
            "crates/pneuma-vault/src/sweep"
        ]
    );
}

#[test]
fn s55_a_run_reads_every_rust_file_and_the_repository_passes() {
    let f = Fixture::empty();
    let text = b"fn f() {\n    std::fs::remove_file(\"x\").ok();\n}\n";
    f.write("crates/pneuma-vault/src/lib.rs", text);
    f.write("crates/pneuma-vault/src/sweep.rs", text);
    f.write(
        "tools/a.rs",
        b"fn f() { std::fs::remove_dir(\"x\").ok(); }\n",
    );
    f.write("tools/b.rs", b"fn f() {}\n\xff\n");
    let input = Input {
        root: &f.root,
        messages: None,
        cargo: None,
    };
    let found: Vec<String> = run_checks(&[Check::Deletes], input)
        .expect("a run")
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        found,
        [
            "crates/pneuma-vault/src/lib.rs:2: remove_file without DELETE-OK",
            "tools/a.rs:1: remove_dir without DELETE-OK",
            "tools/b.rs:0: not UTF-8",
        ]
    );
    let root = common::root();
    let input = Input {
        root: &root,
        messages: None,
        cargo: None,
    };
    assert!(run_checks(&[Check::Deletes], input)
        .expect("the repository's run")
        .is_empty());
}
