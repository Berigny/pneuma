//! Every case of `spikes/vectors/synth/` through the crate: the pseudo-word
//! generator, a text's bytes and a scenario's form (contract sections 2
//! and 3), and the scenario file against the Python reference's form.

#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use pneuma_synth::scenario::{check, text};
use pneuma_synth::words::{syllables, Words, CONSONANTS, MULTIPLIER, TABLE, VOWELS};
use pneuma_synth::{words, Scenario, ScenarioError, FORMAT};
use serde_json::Value;

fn file(name: &str) -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../spikes/vectors/synth")
        .join(name);
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(v["contract"], "synth");
    v["cases"].as_array().unwrap().clone()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn words_cases() {
    let cases = file("words.json");
    assert_eq!(cases.len(), 7);
    for c in cases {
        let name = c["name"].as_str().unwrap();
        let seed = c["input"]["seed"].as_str().unwrap();
        let count: u64 = c["input"]["count"].as_str().unwrap().parse().unwrap();
        let parsed = seed
            .parse::<u64>()
            .ok()
            .filter(|_| !seed.starts_with('0') || seed == "0");
        if let Some(code) = c.get("error") {
            let got = match parsed {
                Some(s) => words(s, count).unwrap_err().code,
                None => {
                    pneuma_synth::scenario::decimal_u64(&Value::from(seed), "seed", 1 << 64)
                        .unwrap_err()
                        .code
                }
            };
            assert_eq!(got, code.as_str().unwrap(), "{name}");
            continue;
        }
        let seed = parsed.unwrap();
        assert_eq!(
            words(seed, count).unwrap(),
            c["expect"]["words"].as_str().unwrap(),
            "{name}"
        );
        if let Some(outputs) = c["expect"].get("outputs") {
            let mut w = Words::new(seed).unwrap();
            for o in outputs.as_array().unwrap() {
                assert_eq!(w.next_u64().to_string(), o.as_str().unwrap(), "{name}");
            }
        }
    }
}

#[test]
fn the_table_and_the_multiplier() {
    assert_eq!(TABLE, "pneuma-syllables/0");
    let s = syllables();
    assert_eq!(s.len(), 32);
    assert_eq!(s[0], "ga");
    assert_eq!(s[1], "gi");
    assert_eq!(s[4], "ka");
    assert_eq!(s[31], "zu");
    assert_eq!(CONSONANTS.len() * VOWELS.len(), 32);
    // No consonant is a hex digit, so no word is all hex.
    assert!(CONSONANTS.chars().all(|c| !c.is_ascii_hexdigit()));
    assert_eq!(MULTIPLIER, 2_685_821_657_736_338_717);
    // Every word has two to four syllables, and each count turns up.
    let mut w = Words::new(99).unwrap();
    let mut lens = std::collections::BTreeSet::new();
    for _ in 0..200 {
        let word = w.word();
        assert!(
            word.len().is_multiple_of(2) && (4..=8).contains(&word.len()),
            "{word}"
        );
        lens.insert(word.len());
    }
    assert_eq!(lens.len(), 3);
}

#[test]
fn text_cases() {
    let cases = file("texts.json");
    assert_eq!(cases.len(), 8);
    for c in cases {
        let name = c["name"].as_str().unwrap();
        let got = text(&c["input"]["text"], "$.text");
        match c.get("error") {
            Some(code) => assert_eq!(got.unwrap_err().code, code.as_str().unwrap(), "{name}"),
            None => assert_eq!(
                hex(&got.unwrap()),
                c["expect"]["bytes"].as_str().unwrap(),
                "{name}"
            ),
        }
    }
}

/// Refusals the envelope cannot carry: text out of printable ASCII, and a
/// carrier that is not lowercase hex of UTF-8 bytes (contract section 2.3).
#[test]
fn texts_the_vectors_cannot_hold() {
    for spec in [
        Value::from("tab\there"),
        Value::from("caf\u{e9}"),
        Value::from("\u{7f}"),
        serde_json::json!({"utf8_hex": "ff"}),
        serde_json::json!({"utf8_hex": "4"}),
        serde_json::json!({"utf8_hex": "4A"}),
        serde_json::json!({"utf8_hex": 41}),
        serde_json::json!({"utf8_hex": "41", "note": 1}),
        serde_json::json!({"utf8_hex": "41", "other": "x"}),
        serde_json::json!({"words": {"seed": "1", "count": "1"}, "utf8_hex": "41"}),
        serde_json::json!({"words": {"seed": "1", "count": "1", "more": "1"}}),
        serde_json::json!({"words": "1"}),
        serde_json::json!({"words": {"seed": "1", "other": "1"}}),
        serde_json::json!(["a", ["b"]]),
        Value::Null,
        Value::Bool(true),
    ] {
        assert_eq!(text(&spec, "$").unwrap_err().code, "bad-text", "{spec}");
    }
    let e = text(&serde_json::json!(["ok", "tab\there"]), "$.t").unwrap_err();
    assert_eq!(e, ScenarioError::new("bad-text", "$.t[1]"));
    for spec in [
        serde_json::json!({"words": {"seed": "0", "count": "1"}}),
        serde_json::json!({"words": {"seed": "1", "count": "65536"}}),
        serde_json::json!({"words": {"seed": "01", "count": "1"}}),
    ] {
        assert_eq!(text(&spec, "$").unwrap_err().code, "bad-decimal", "{spec}");
    }
    // The edges that are taken.
    assert_eq!(text(&Value::from(" ~"), "$").unwrap(), b" ~");
    assert_eq!(
        text(&serde_json::json!({"utf8_hex": "", "note": "empty"}), "$").unwrap(),
        b""
    );
    let long = text(
        &serde_json::json!({"words": {"seed": "1", "count": "65535"}}),
        "$",
    )
    .unwrap();
    assert!(long.len() > 65535);
}

#[test]
fn form_cases() {
    let cases = file("forms.json");
    assert_eq!(cases.len(), 17);
    for c in cases {
        let name = c["name"].as_str().unwrap();
        let got = check(&c["input"]["scenario"]);
        match c.get("error") {
            Some(code) => assert_eq!(got.unwrap_err().code, code.as_str().unwrap(), "{name}"),
            None => {
                got.unwrap();
                let s = Scenario::from_value(c["input"]["scenario"].clone()).unwrap();
                assert_eq!(
                    s.steps().len().to_string(),
                    c["expect"]["steps"].as_str().unwrap()
                );
            }
        }
    }
}

/// The minimal scenario of F1, from the vector file.
fn minimal() -> Value {
    file("forms.json")[0]["input"]["scenario"].clone()
}

fn refused(edit: impl FnOnce(&mut Value)) -> ScenarioError {
    let mut s = minimal();
    edit(&mut s);
    check(&s).unwrap_err()
}

/// Each part of the form the vectors do not reach (contract section 3).
#[test]
fn the_form_member_by_member() {
    check(&minimal()).unwrap();
    assert_eq!(Scenario::parse("not json").unwrap_err().code, "bad-format");
    assert_eq!(refused(|s| s["format"] = Value::from(1)).code, "bad-format");
    assert_eq!(FORMAT, "pneuma-scenario/0");
    let member = |f: &dyn Fn(&mut Value)| {
        let mut s = minimal();
        f(&mut s);
        check(&s).unwrap_err()
    };
    for name in pneuma_synth::scenario::SETUP {
        let e = member(&|s| {
            s["setup"].as_object_mut().unwrap().remove(name);
        });
        assert_eq!(e, ScenarioError::new("bad-member", "$.setup"), "{name}");
    }
    for (name, value) in [
        ("vault_seed", "0g"),
        ("vault_seed", ""),
        ("capture_seed", "abc"),
        ("signer_seed", "ab"),
        ("recovery", "07"),
        ("scope", "5c0b"),
        ("scope", "5C0BE5C0BE5C0BE5C0BE5C0BE5C0BE00"),
        ("caller", "x"),
        ("setting_at", "yesterday"),
        ("clock", "2026-12-05"),
    ] {
        let e = member(&|s| s["setup"][name] = Value::from(value));
        assert_eq!(
            e,
            ScenarioError::new("bad-member", &format!("$.setup.{name}")),
            "{name}"
        );
    }
    let mut s = minimal();
    s["setup"]["person"] = Value::from(format!("human:{}", "0f".repeat(16)));
    assert_eq!(check(&s), Ok(()));
    for value in [
        Value::from(format!("human:{}", "0F".repeat(16))),
        Value::from("human:0f"),
        Value::from("0f".repeat(16)),
        Value::from(format!("agent:{}", "0f".repeat(16))),
        Value::from(7),
    ] {
        let e = member(&|s| s["setup"]["person"] = value.clone());
        assert_eq!(
            e,
            ScenarioError::new("bad-member", "$.setup.person"),
            "{value}"
        );
    }
    for name in ["vault_clock", "capture_clock"] {
        let e = member(&|s| s["setup"][name] = Value::from("x"));
        assert_eq!(e.at, format!("$.setup.{name}"));
        let e = member(&|s| s["setup"][name] = serde_json::json!(["x"]));
        assert_eq!(e.at, format!("$.setup.{name}[0]"));
    }
    assert_eq!(
        member(&|s| s["steps"] = serde_json::json!([])).code,
        "bad-step"
    );
    assert_eq!(
        member(&|s| s["steps"] = serde_json::json!([{"no": "step"}])).code,
        "bad-step"
    );
    assert_eq!(
        member(&|s| s["steps"] = serde_json::json!([{"step": "idle", "more": "x"}])),
        ScenarioError::new("bad-member", "$.steps[0]")
    );
    for later in pneuma_synth::scenario::LATER {
        assert_eq!(
            member(&|s| s["steps"] = serde_json::json!([{ "step": later }])).code,
            "later-step"
        );
    }
    for (step, code) in [
        (
            serde_json::json!({"step": "idle", "expect": {"records": []}}),
            None,
        ),
        (serde_json::json!({"step": "export"}), None),
        (serde_json::json!({"step": "expect"}), None),
        (serde_json::json!({"step": "verify", "of": "vault"}), None),
        (serde_json::json!({"step": "verify", "of": "export"}), None),
        (
            serde_json::json!({"step": "verify", "of": "disk"}),
            Some("bad-member"),
        ),
        (serde_json::json!({"step": "verify"}), Some("bad-member")),
        (
            serde_json::json!({"step": "clock", "advance": "9007199254740992"}),
            Some("bad-decimal"),
        ),
        (
            serde_json::json!({"step": "clock", "advance": "9007199254740991"}),
            None,
        ),
        (
            serde_json::json!({"step": "recall", "query": {"text": "a", "place": "b1", "includes": "b0", "cites": "17", "limit": "4294967295"}}),
            None,
        ),
        (
            serde_json::json!({"step": "recall", "query": {"text": "a", "limit": "4294967296"}}),
            Some("bad-decimal"),
        ),
        (
            serde_json::json!({"step": "recall", "query": {"text": "a", "place": 1}}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "recall", "query": {"text": "\t"}}),
            Some("bad-text"),
        ),
        (
            serde_json::json!({"step": "capture", "event": {"event": "end", "session": "s"}}),
            None,
        ),
        (
            serde_json::json!({"step": "capture", "event": {"event": "end", "session": "s", "client": "codex"}}),
            None,
        ),
        (
            serde_json::json!({"step": "capture", "event": {"event": "end"}}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "capture", "event": {"event": "end", "session": 1}}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "capture", "event": {"event": "prompt", "session": "s", "turn": "t", "text": "hi"}}),
            None,
        ),
        (serde_json::json!({"step": "checkpoint"}), None),
        (
            serde_json::json!({"step": "checkpoint", "size": "1"}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "erase", "record": "sha256:0000000000000000000000000000000000000000000000000000000000000000", "by": "human:00000000000000000000000000000000"}),
            None,
        ),
        (
            serde_json::json!({"step": "erase", "record": "sha256:0000000000000000000000000000000000000000000000000000000000000000"}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "erase", "record": "sha256:000000000000000000000000000000000000000000000000000000000000000", "by": "human:00000000000000000000000000000000"}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "erase", "record": "sha256:000000000000000000000000000000000000000000000000000000000000000g", "by": "human:00000000000000000000000000000000"}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "erase", "record": "sha512:0000000000000000000000000000000000000000000000000000000000000000", "by": "human:00000000000000000000000000000000"}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "erase", "record": "sha256:0000000000000000000000000000000000000000000000000000000000000000", "by": "human:0000000000000000000000000000000"}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "paste", "session": "s", "id": "p", "text": "hi"}),
            None,
        ),
        (
            serde_json::json!({"step": "paste", "session": "s", "id": "p"}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "paste", "session": 1, "id": "p", "text": "hi"}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "paste", "session": "s", "id": 1, "text": "hi"}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "paste", "session": "s", "id": "p", "text": "\t"}),
            Some("bad-text"),
        ),
        (
            serde_json::json!({"step": "capture", "event": {"event": "stop", "session": "s", "turn": "t", "text": "hi", "event_id": "e", "labels": [], "origin": "person"}}),
            None,
        ),
        (
            serde_json::json!({"step": "capture", "event": {"event": "display", "session": "s", "turn": "t"}}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "capture", "event": {"event": "prompt", "session": "s", "turn": "t", "text": "\t"}}),
            Some("bad-text"),
        ),
        (
            serde_json::json!({"step": "capture", "event": {"event": "prompt", "session": "s", "turn": 2, "text": "a"}}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "capture", "event": {"event": "tool", "session": "s", "turn": "t", "kind": "shell", "input": {"form": "json", "text": "{}"}, "output": {"form": "text", "text": "x"}}}),
            None,
        ),
        (
            serde_json::json!({"step": "capture", "event": {"event": "tool", "session": "s", "turn": "t", "kind": "shell", "input": {"form": "xml", "text": "{}"}, "output": {"form": "text", "text": "x"}}}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "capture", "event": {"event": "tool", "session": "s", "turn": "t", "kind": "shell", "input": {"form": "json"}, "output": {"form": "text", "text": "x"}}}),
            Some("bad-member"),
        ),
        (
            serde_json::json!({"step": "capture", "event": {"event": "tool", "session": "s", "turn": "t", "kind": "shell", "input": {"form": "json", "text": "{}"}, "output": {"form": "text", "text": "\t"}}}),
            Some("bad-text"),
        ),
    ] {
        let mut s = minimal();
        s["steps"] = Value::Array(vec![step.clone()]);
        assert_eq!(check(&s).err().map(|e| e.code), code, "{step}");
    }
    // Plants.
    let plant = |p: Value| {
        let mut s = minimal();
        s["plants"] = p;
        check(&s).err()
    };
    assert_eq!(plant(serde_json::json!({})).unwrap().code, "bad-plant");
    assert_eq!(
        plant(
            serde_json::json!([{"plant": "blob-byte", "record": "x", "after": "1", "steps": []}])
        ),
        None
    );
    assert_eq!(
        plant(
            serde_json::json!([{"plant": "object-row", "record": "x", "after": "0", "steps": [{"step": "idle"}]}])
        ),
        None
    );
    assert_eq!(
        plant(
            serde_json::json!([{"plant": "blob-byte", "record": "x", "after": "1", "steps": {}}])
        )
        .unwrap()
        .code,
        "bad-plant"
    );
    assert_eq!(
        plant(serde_json::json!([{"plant": "blob-byte", "record": "x", "after": "1", "steps": [{"step": "card"}]}]))
            .unwrap(),
        ScenarioError::new("later-step", "$.plants[0].steps[0]: card")
    );
    assert_eq!(
        plant(serde_json::json!([{"plant": "blob-byte", "record": "x", "after": "1"}])).unwrap(),
        ScenarioError::new("bad-member", "$.plants[0]")
    );
    // The optional members.
    let mut s = minimal();
    s["about"] = Value::from("x");
    s["names"] = serde_json::json!({"b": "sha256:00"});
    let s = Scenario::from_value(s).unwrap();
    assert_eq!(s.name("b"), Some("sha256:00"));
    assert_eq!(s.name("a"), None);
    assert!(s.plants().is_empty());
}

/// The scenario file: its form, its three names, its plants, and every
/// step holding the reference's outcome.
#[test]
fn the_three_turns_scenario() {
    let s = Scenario::parse(include_str!("../scenarios/three-turns.json")).unwrap();
    assert_eq!(s.value()["name"], "three-turns");
    for name in ["a", "b", "c"] {
        assert!(s.name(name).unwrap().starts_with("sha256:"));
    }
    assert!(s.steps().iter().all(|x| x.get("expect").is_some()));
    assert_eq!(s.plants().len(), 2);
    for p in s.plants() {
        assert_eq!(p["record"], s.name("b").unwrap());
    }
}
