//! The rule-set check (`docs/contracts/scan.md`, section 13): every rule
//! set under `rules/` loads, passes the rule engine's checker, is named
//! for its file, and has the hash `pneuma-decide` compiles in.

mod common;

use common::Fixture;
use pneuma_decide::{SHIPPED, TEXTS};
use pneuma_scan::{rule_set_name, rules, run_checks, Check, Input, RULES_DIR};

/// What the check says of a set `pneuma-decide` does not compile in.
const UNSHIPPED: &str = "not a set pneuma-decide ships";

/// What it says of a shipped set whose hash is another.
const OTHER_HASH: &str = "hash not the one pneuma-decide compiles in";

/// A set the checker passes, named `pneuma-rules-a/0`, which
/// `pneuma-decide` does not ship.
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
fn s58_a_shipped_set_as_compiled_in_has_no_finding() {
    for ((name, _, _), text) in SHIPPED.into_iter().zip(TEXTS) {
        let path = format!("rules/{name}.toml");
        assert!(found(&path, text.as_bytes()).is_empty(), "{name}");
        // A comment changes nothing the hash covers.
        let noted = format!("# A note.\n{text}");
        assert!(found(&path, noted.as_bytes()).is_empty(), "{name}");
    }
}

#[test]
fn s58_a_set_with_another_hash_or_name_is_a_finding() {
    for (i, ((name, id, _), text)) in SHIPPED.into_iter().zip(TEXTS).enumerate() {
        let path = format!("rules/{name}.toml");
        // Another version of the set: named for its file, but not the one
        // compiled in.
        let later = text.replace(id, &id.replace("/0", "/1"));
        assert_ne!(later, text);
        assert_eq!(
            found(&path, later.as_bytes()),
            [format!("{path}:0: {OTHER_HASH}")],
            "{name}"
        );
        // A limit moved by one.
        let moved = text.replace("max_held = ", "max_held = 1");
        assert_ne!(moved, text);
        assert_eq!(
            found(&path, moved.as_bytes()),
            [format!("{path}:0: {OTHER_HASH}")],
            "{name}"
        );
        // Another shipped set's text under this name: named for another
        // file, and with another hash.
        let other = TEXTS[(i + 1) % TEXTS.len()];
        assert_eq!(
            found(&path, other.as_bytes()),
            [
                format!("{path}:0: id not named for its file"),
                format!("{path}:0: {OTHER_HASH}")
            ],
            "{name}"
        );
    }
    // A set that passes the checker, at any version, but that
    // `pneuma-decide` does not ship.
    assert_eq!(
        found("rules/a.toml", SET.as_bytes()),
        [format!("rules/a.toml:0: {UNSHIPPED}")]
    );
    let later = SET.replace("pneuma-rules-a/0", "pneuma-rules-a/12");
    assert_eq!(
        found("rules/a.toml", later.as_bytes()),
        [format!("rules/a.toml:0: {UNSHIPPED}")]
    );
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
            [
                "rules/a.toml:0: id not named for its file".to_string(),
                format!("rules/a.toml:0: {UNSHIPPED}")
            ],
            "{id}"
        );
    }
    // Each finding of the checker, as its lint and part.
    let unread = SET.replace("[[\"g\", \"?x\"]]", "[[\"q\", \"?x\"]]");
    assert_eq!(
        found("rules/b.toml", unread.as_bytes()),
        [
            "rules/b.toml:0: id not named for its file".to_string(),
            "rules/b.toml:0: unknown-predicate rule:r".to_string(),
            format!("rules/b.toml:0: {UNSHIPPED}")
        ]
    );
    let given = unread.replace("origin = \"derived\"", "origin = \"checked\"");
    assert_eq!(
        found("rules/a.toml", given.as_bytes()),
        [
            "rules/a.toml:0: unknown-predicate rule:r".to_string(),
            "rules/a.toml:0: derived-and-given predicate:p".to_string(),
            format!("rules/a.toml:0: {UNSHIPPED}")
        ]
    );
    // A shipped set the checker refuses, as its hash is another too.
    let refused = TEXTS[0].replacen("origin = \"derived\"", "origin = \"checked\"", 1);
    let got = found("rules/place.toml", refused.as_bytes());
    assert!(got.len() >= 2, "{got:?}");
    assert_eq!(
        got.last().unwrap(),
        &format!("rules/place.toml:0: {OTHER_HASH}")
    );
}

#[test]
fn s58_a_run_reads_every_set_and_only_sets() {
    let f = Fixture::with_lists("");
    f.write("rules/place.toml", TEXTS[0].as_bytes());
    f.write("rules/decay.toml", TEXTS[1].as_bytes());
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
    // A run sorts each check's findings.
    let want = [
        format!("rules/a.toml:0: {UNSHIPPED}"),
        "rules/b.toml:0: id not named for its file".to_string(),
        format!("rules/b.toml:0: {UNSHIPPED}"),
        "rules/c.toml:0: not UTF-8".to_string(),
        format!("rules/decay.toml:0: {OTHER_HASH}"),
        "rules/decay.toml:0: id not named for its file".to_string(),
    ];
    assert_eq!(summary(&[Check::Rules]), want);
    // A file that is not UTF-8 is reported once however many checks read
    // it.
    assert_eq!(summary(&[Check::Leak, Check::Rules]), want);
    assert!(summary(&[Check::Deletes]).is_empty());
}
