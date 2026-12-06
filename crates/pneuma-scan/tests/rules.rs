//! The rule-set check (`docs/contracts/scan.md`, section 13): every rule
//! set under `rules/` loads, passes the rule engine's checker and is named
//! for its file.

mod common;

use common::Fixture;
use pneuma_scan::{rule_set_name, rules, run_checks, Check, Input, RULES_DIR};

/// A set that passes, named `pneuma-rules-a/0`.
const SET: &str = "id = \"pneuma-rules-a/0\"\nengine = \"pneuma-reason/0\"\nlimits = { max_facts = 1, max_candidates = 1, max_held = 1 }\npredicate = [{ name = \"g\", args = [\"record\"], origin = \"checked\" }, { name = \"p\", args = [\"record\"], origin = \"derived\" }]\nrule = [{ id = \"r\", kind = \"default\", head = [\"p\", \"?x\"], body = [[\"g\", \"?x\"]] }]\n";

fn found(path: &str, bytes: &[u8]) -> Vec<String> {
    rules(path, bytes).iter().map(ToString::to_string).collect()
}

#[test]
fn s58_only_a_toml_file_directly_under_rules_is_a_set() {
    assert_eq!(RULES_DIR, "rules/");
    assert_eq!(rule_set_name("rules/place.toml"), Some("place"));
    for path in [
        "rules/.toml",
        "rules/a/b.toml",
        "rules/a.json",
        "rules/README.md",
        "a/rules/b.toml",
        "rules.toml",
        "rules/a.toml.bak",
    ] {
        assert_eq!(rule_set_name(path), None, "{path}");
        assert!(found(path, b"not a set").is_empty(), "{path}");
    }
}

#[test]
fn s58_a_set_that_passes_has_no_finding() {
    assert!(found("rules/a.toml", SET.as_bytes()).is_empty());
    // Any version of the set's name.
    let later = SET.replace("pneuma-rules-a/0", "pneuma-rules-a/12");
    assert!(found("rules/a.toml", later.as_bytes()).is_empty());
}

#[test]
fn s58_each_failure_is_a_finding_at_line_0() {
    assert_eq!(
        found("rules/a.toml", b"bad \xff"),
        ["rules/a.toml:0: not UTF-8"]
    );
    assert_eq!(
        found("rules/a.toml", b"id = "),
        ["rules/a.toml:0: load not-toml"]
    );
    // Every load code, in the engine's order.
    let two = SET
        .replace("pneuma-rules-a/0", "pneuma-rules-A/0")
        .replace("pneuma-reason/0", "pneuma-reason/9");
    assert_eq!(
        found("rules/a.toml", two.as_bytes()),
        [
            "rules/a.toml:0: load bad-id",
            "rules/a.toml:0: load wrong-engine"
        ]
    );
    let atom = SET.replace("\"g\", \"?x\"", "\"g\"");
    assert_eq!(
        found("rules/a.toml", atom.as_bytes()),
        ["rules/a.toml:0: load bad-atom"]
    );
    // A set named for another file, or for none.
    for id in [
        "pneuma-rules-b/0",
        "pneuma-rules-ab/0",
        "pneuma-rules-a-b/0",
    ] {
        assert_eq!(
            found(
                "rules/a.toml",
                SET.replace("pneuma-rules-a/0", id).as_bytes()
            ),
            ["rules/a.toml:0: id not named for its file"],
            "{id}"
        );
    }
    // Each finding of the checker, as its lint and part.
    let unread = SET.replace("[[\"g\", \"?x\"]]", "[[\"q\", \"?x\"]]");
    assert_eq!(
        found("rules/b.toml", unread.as_bytes()),
        [
            "rules/b.toml:0: id not named for its file",
            "rules/b.toml:0: unknown-predicate rule:r"
        ]
    );
    let given = unread.replace("origin = \"derived\"", "origin = \"checked\"");
    assert_eq!(
        found("rules/a.toml", given.as_bytes()),
        [
            "rules/a.toml:0: unknown-predicate rule:r",
            "rules/a.toml:0: derived-and-given predicate:p"
        ]
    );
}

#[test]
fn s58_a_run_reads_every_set_and_only_sets() {
    let f = Fixture::with_lists("");
    f.write("rules/a.toml", SET.as_bytes());
    f.write("rules/b.toml", SET.as_bytes());
    f.write("rules/c.toml", b"bad \xff");
    f.write("rules/notes/d.toml", b"not a set");
    f.write("rules/README.md", b"Notes.\n");
    f.write("docs/e.toml", b"not a set");
    let input = Input {
        root: &f.root,
        messages: None,
        cargo: None,
    };
    let summary = |checks: &[Check]| -> Vec<String> {
        run_checks(checks, input)
            .expect("a run")
            .iter()
            .map(ToString::to_string)
            .collect()
    };
    assert_eq!(
        summary(&[Check::Rules]),
        [
            "rules/b.toml:0: id not named for its file",
            "rules/c.toml:0: not UTF-8"
        ]
    );
    // A file that is not UTF-8 is reported once however many checks read
    // it.
    assert_eq!(
        summary(&[Check::Leak, Check::Rules]),
        [
            "rules/b.toml:0: id not named for its file",
            "rules/c.toml:0: not UTF-8"
        ]
    );
    assert!(summary(&[Check::Deletes]).is_empty());
}
