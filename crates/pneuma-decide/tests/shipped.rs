//! Foundation step F3.4's shipped sets (`docs/contracts/decide.md`, D32 to
//! D36): each hash equals CER's `canon::digest` of the set's normalised
//! value, for every shipped set and every set the vectors name; a changed
//! rule file refuses to load; the decay windows and the type list are read
//! from the sets; and each rule-set record seals to the profile's bytes.

// Reads the vector files and the rule sets from disk, which the library
// never does.
#![allow(clippy::disallowed_methods)]
#![allow(clippy::unwrap_used)]
// CER's JSON numbers are binary floats: each integer of a normalised set is
// written as one to hand it to `canon::digest` (all are within 2^53 - 1).
#![allow(clippy::disallowed_types)]
#![allow(clippy::float_arithmetic)]

mod common;

use common::{case_named, cases, root, rules_text, shipped, text};
use pneuma_decide::{
    day_secs, load, place_decision, place_run, recall_decision, recall_run, rule_set_record,
    BuildError, DecayParams, DecideError, PlaceFacts, RecallFacts, Refused, SHIPPED, TEXTS,
};
use pneuma_evidence::canon;
use pneuma_evidence::json::Value as Cer;
use pneuma_place::{Open, Part, PartKind};
use pneuma_profile::{seal, RecordId, Seq, Timestamp};
use pneuma_rules::{compile, normalise, parse_toml, Json, RuleSet};
use serde_json::Value;

/// The largest integer a binary float holds exactly.
const SAFE: i64 = (1 << 53) - 1;

/// The normalised value as CER's JSON, member for member: a structural
/// copy, so the digest below is CER's own canonical form of it, not the
/// engine's bytes read back.
fn cer(j: &Json) -> Cer {
    match j {
        Json::Bool(b) => Cer::Bool(*b),
        Json::Int(n) => {
            assert!((-SAFE..=SAFE).contains(n), "{n} is past 2^53 - 1");
            Cer::Number(*n as f64)
        }
        Json::Str(s) => Cer::String(s.clone()),
        Json::List(items) => Cer::Array(items.iter().map(cer).collect()),
        Json::Map(members) => {
            Cer::Object(members.iter().map(|(k, v)| (k.clone(), cer(v))).collect())
        }
    }
}

/// The hash, checked against CER's digest of the same value.
fn digest_agrees(rs: &RuleSet, at: &str) -> String {
    let ours = pneuma_rules::hash(rs);
    assert_eq!(ours, canon::digest(&cer(&normalise(rs))), "{at}");
    ours
}

/// D32: each shipped set's hash, the one compiled in beside its text,
/// equals CER's `canon::digest` of its normalised value.
#[test]
fn d32_each_shipped_hash_is_cers_digest() {
    for (c, (name, id, hash)) in shipped().sets().into_iter().zip(SHIPPED) {
        assert_eq!((c.id(), c.hash()), (id, hash), "{name}");
        assert_eq!(digest_agrees(c.rule_set(), name), hash);
        let file = parse_toml(&rules_text(name)).unwrap();
        assert_eq!(digest_agrees(&file, name), hash, "rules/{name}.toml");
    }
}

/// A vector set's text: its lines, each ending in a line feed, a line that
/// is no printable ASCII carried as `utf8_hex`.
fn lines_text(lines: &Value) -> String {
    lines
        .as_array()
        .unwrap()
        .iter()
        .map(|line| match line.as_str() {
            Some(plain) => format!("{plain}\n"),
            None => {
                let hex = text(&line["utf8_hex"]);
                let bytes: Vec<u8> = (0..hex.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                    .collect();
                format!("{}\n", String::from_utf8(bytes).unwrap())
            }
        })
        .collect()
}

/// D32: every set the engine's vectors give a hash for, and every changed
/// set the decide vectors name (the V12 taint lists, the L11 abstain
/// orders, the U2 windows), has as its hash CER's digest of its value.
#[test]
fn d32_each_vector_hash_is_cers_digest() {
    let mut seen = 0;
    for file in ["hash", "conformance", "random"] {
        let bytes =
            std::fs::read(root().join(format!("spikes/vectors/reason/{file}.json"))).unwrap();
        let json: Value = serde_json::from_slice(&bytes).unwrap();
        for case in json["cases"].as_array().unwrap() {
            let Some(want) = case["expect"].get("hash") else {
                continue;
            };
            let rs = parse_toml(&lines_text(&case["input"]["rules"])).unwrap();
            let at = format!("{file} {}", text(&case["name"]));
            assert_eq!(digest_agrees(&rs, &at), text(want), "{at}");
            seen += 1;
        }
    }
    assert_eq!(seen, 82 + 81 + 2000);
    let mut changed = 0;
    for (file, prefix) in [("evidence", "V12-"), ("recall", "L11-"), ("sets", "U2-")] {
        for case in cases(file) {
            if !case.name().starts_with(prefix) {
                continue;
            }
            let Some(want) = case.json["expect"].get("hash") else {
                continue;
            };
            let input = &case.json["input"];
            let changed_text = match file {
                "evidence" => common::evidence_with_sources(&strings(&input["taint_sources"])),
                "recall" => common::recall_with_order(&strings(&input["order"])),
                _ => common::decay_with(text(&input["param"]), text(&input["value"])),
            };
            let rs = parse_toml(&changed_text).unwrap();
            assert_eq!(
                digest_agrees(&rs, case.name()),
                text(want),
                "{}",
                case.name()
            );
            changed += 1;
        }
    }
    assert_eq!(changed, 9 + 6 + 6);
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| text(s).to_string())
        .collect()
}

/// The shipped texts with set `i`'s replaced.
fn with(i: usize, changed: &str) -> Result<pneuma_decide::Shipped, DecideError> {
    let mut texts = TEXTS;
    texts[i] = changed;
    load(texts)
}

/// D33: the texts compiled in are the files under `rules/`; each loads;
/// and a changed rule file refuses to load: a parameter moved by one, a
/// rule's body changed or an enum value added gives another hash, a new
/// id another id, and a text that is no rule set its codes. A comment or a
/// blank line changes nothing the hash covers, so it loads.
#[test]
fn d33_a_changed_rule_file_refuses_to_load() {
    for ((name, _, _), compiled_in) in SHIPPED.into_iter().zip(TEXTS) {
        assert_eq!(compiled_in, rules_text(name), "{name}");
    }
    assert!(load(TEXTS).is_ok());
    for (i, (name, id, _)) in SHIPPED.into_iter().enumerate() {
        let base = TEXTS[i];
        let moved = base.replace("max_facts = ", "max_facts = 1");
        assert_ne!(moved, base, "{name}");
        match with(i, &moved) {
            Err(DecideError::OtherHash { set, got }) => {
                assert_eq!(set, name);
                assert_eq!(got, pneuma_rules::hash(&parse_toml(&moved).unwrap()));
            }
            other => panic!("{name}: {:?}", other.err()),
        }
        let renamed = base.replace(id, &format!("{}1", id.trim_end_matches('0')));
        assert!(matches!(
            with(i, &renamed),
            Err(DecideError::OtherId { set, ref got }) if set == name && got.ends_with("/1")
        ));
        match with(i, &format!("{base}\nnot = [toml")) {
            Err(e @ DecideError::NotLoaded { set, .. }) => {
                assert_eq!(set, name);
                assert_eq!(e.code(), "not-loaded");
            }
            other => panic!("{name}: {:?}", other.err()),
        }
        let commented = format!("# a note on {name}\n\n{base}\n# the end\n");
        assert!(with(i, &commented).is_ok(), "{name}");
    }
    let fewer = common::evidence_with_sources(&["web-fetch".into(), "outside-tool".into()]);
    assert!(matches!(
        with(1, &fewer),
        Err(DecideError::OtherHash {
            set: "evidence",
            ..
        })
    ));
}

/// D34: the decay windows are the decay set's parameters, and a set whose
/// windows are missing, negative, past 2^32 - 1, not integers, or whose
/// period is not the profile's, is refused naming the parameter.
#[test]
fn d34_the_decay_windows_are_the_sets_parameters() {
    let d = &shipped().decay;
    let w = d.windows;
    assert_eq!(
        (w.thin_rolloff, w.disputed_expiry, w.fade_every, w.fade_out),
        (1, 2, 7, 3)
    );
    assert_eq!(d.period_secs, 345_600);
    assert_eq!(d.set().id(), "pneuma-rules-decay/0");
    let read = |param: &str, value: &str| {
        let text = common::decay_with(param, value);
        DecayParams::read(compile(parse_toml(&text).unwrap()).unwrap())
    };
    for param in ["thin_rolloff", "disputed_expiry", "fade_every", "fade_out"] {
        let ok = read(param, "4294967295").unwrap().windows;
        let got = [
            ok.thin_rolloff,
            ok.disputed_expiry,
            ok.fade_every,
            ok.fade_out,
        ];
        assert_eq!(got.iter().filter(|v| **v == u32::MAX).count(), 1, "{param}");
        assert_eq!(read(param, "0").unwrap().period_secs, 345_600);
        for bad in [
            "-1",
            "4294967296",
            "\"1\"",
            "{ enum = \"none\", values = [] }",
        ] {
            let text = common::decay_with(param, bad);
            let Ok(rs) = parse_toml(&text) else {
                continue;
            };
            let Ok(c) = compile(rs) else {
                continue;
            };
            match DecayParams::read(c) {
                Err(e @ DecideError::BadParam { .. }) => {
                    assert_eq!(e.code(), "bad-param");
                    assert!(e.to_string().contains(param), "{param} {bad}: {e}");
                }
                other => panic!("{param} = {bad}: {:?}", other.err().map(|e| e.to_string())),
            }
        }
        let without = rules_text("decay")
            .lines()
            .filter(|l| !l.starts_with(&format!("{param} = ")))
            .collect::<Vec<_>>()
            .join("\n");
        let got = DecayParams::read(compile(parse_toml(&without).unwrap()).unwrap());
        assert!(matches!(got, Err(DecideError::BadParam { param: p, .. }) if p == param));
    }
    for period in ["345599", "345601", "0"] {
        let got = read("period_secs", period);
        assert!(matches!(
            got,
            Err(DecideError::BadParam {
                param: "period_secs",
                ..
            })
        ));
    }
}

/// D34: the evidence set's day is the profile's. Its `day_secs` of 86,400
/// is read as it is; a day a second either side of it, or of 0, or a value
/// that is no integer, or none, is `bad-param` naming it, so the set and
/// the state fold's `day_of` cannot count "once per record per day" two
/// ways (reading 69).
#[test]
fn d34_the_evidence_sets_day_is_the_profiles() {
    assert_eq!(day_secs(shipped().evidence.rule_set()), Ok(86_400));
    let read = |value: &str| {
        let text = common::set_with("evidence", "day_secs", value);
        day_secs(compile(parse_toml(&text).unwrap()).unwrap().rule_set())
    };
    assert_eq!(read("86400"), Ok(86_400));
    let bad = Err(DecideError::BadParam {
        set: "pneuma-rules-evidence/0".to_string(),
        param: "day_secs",
    });
    for value in ["86399", "86401", "0", "-86400", "\"86400\""] {
        assert_eq!(read(value), bad, "day_secs = {value}");
    }
    let without = rules_text("evidence")
        .lines()
        .filter(|l| !l.starts_with("day_secs = "))
        .collect::<Vec<_>>()
        .join("\n");
    let rs = compile(parse_toml(&without).unwrap()).unwrap();
    assert_eq!(day_secs(rs.rule_set()), bad);
}

/// D35: the default place a capture stores comes from the place set's
/// type list: with nothing open, a text gives `b1`, an image `b2`, a sound
/// `b3` and a tool call or its result `b6`, each with no "also" entry;
/// a text beside an image is under `b1` and also `b2`. The evidence set's tool kinds
/// are its enum `tool`.
#[test]
fn d35_the_type_list_and_tool_kinds_are_the_sets() {
    let s = shipped();
    let part = |kind: PartKind, media: Option<&str>| Part {
        kind,
        media_type: media.map(str::to_string),
    };
    for (p, want) in [
        (part(PartKind::Text, None), "b1"),
        (part(PartKind::Attachment, Some("image/png")), "b2"),
        (part(PartKind::Attachment, Some("audio/ogg")), "b3"),
        (part(PartKind::ToolUse, None), "b6"),
        (part(PartKind::ToolResult, None), "b6"),
    ] {
        let got = s.stored_default(std::slice::from_ref(&p), &Open::none());
        assert_eq!(got.place.to_string(), want, "{p:?}");
        assert!(got.also.is_empty(), "{p:?}");
    }
    let both = s.stored_default(
        &[
            part(PartKind::Text, None),
            part(PartKind::Attachment, Some("image/png")),
        ],
        &Open::none(),
    );
    assert_eq!(both.place.to_string(), "b1");
    assert_eq!(
        both.also
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["b2"]
    );
    let kinds: Vec<&str> = s.tool_kinds().iter().map(String::as_str).collect();
    let evidence = parse_toml(&rules_text("evidence")).unwrap();
    let tool: Vec<&str> = evidence.enums()["tool"]
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(kinds, tool);
    assert!(kinds.contains(&"web-fetch"));
}

/// D36: each set's rule-set record seals: subject the set's id, written by
/// the service, its content the normalised value whose digest is its
/// hash; the decay set's record is the profile's O1-rules byte for byte.
#[test]
fn d36_each_rule_set_record_seals_to_the_profiles_bytes() {
    let received = pneuma_evidence::time::parse("2026-12-07T09:15:00.123Z").unwrap();
    let records = shipped().records(Seq(41), received);
    assert_eq!(records.len(), 6);
    for (r, (name, id, hash)) in records.iter().zip(SHIPPED) {
        let (rid, bytes) = seal(r).unwrap_or_else(|e| panic!("{name}: {e}"));
        let sealed = pneuma_evidence::json::parse(&bytes).unwrap();
        let content = sealed.get("content").unwrap();
        assert_eq!(content.get("hash").unwrap().as_str(), Some(hash), "{name}");
        assert_eq!(
            canon::digest(content.get("inline").unwrap()),
            hash,
            "{name}"
        );
        assert_eq!(
            sealed.get("subject").unwrap().get("key").unwrap().as_str(),
            Some(id)
        );
        assert_eq!(RecordId::parse(rid.as_str()).as_ref(), Some(&rid));
    }
    let o1 = common::profile_case("objects", "O1-rules");
    let decay = rule_set_record(shipped().decay.set(), Seq(41), received);
    let (rid, bytes) = seal(&decay).unwrap();
    assert_eq!(
        String::from_utf8(bytes).unwrap(),
        text(&o1["expect"]["canonical"])
    );
    assert_eq!(rid.as_str(), text(&o1["expect"]["id"]));
    let later: Timestamp = pneuma_evidence::time::parse("2026-12-11T09:15:00.123Z").unwrap();
    let next = rule_set_record(shipped().decay.set(), Seq(42), later);
    let (other, _) = seal(&next).unwrap();
    assert_ne!(other, rid, "a later read is a later record");
}

/// D37: every refusal of a shipped set names its code, and every code is
/// listed; a batch's refusal reads as its problems.
#[test]
fn d37_each_error_code_is_listed() {
    let codes: Vec<&str> = DecideError::CODES.to_vec();
    let listed = common::contract_codes("Error");
    assert_eq!(codes, listed);
    let r = Refused { problems: vec![] };
    assert!(r.codes().is_empty());
    let batch = pneuma_evidence::json::parse(b"{\"read_seq\":\"1\",\"open\":[]}").unwrap();
    let Err(refused) = shipped().place_facts(&batch) else {
        panic!("a batch with no records, claims or retractions loads");
    };
    assert_eq!(refused.codes(), [BuildError::BadInput; 3]);
    assert_eq!(
        refused.to_string(),
        "bad-input at /records; bad-input at /claims; bad-input at /retractions"
    );
}

/// A set compiled from the shipped text of `name` with `from` made `to`.
fn changed_set(name: &str, from: &str, to: &str) -> pneuma_rules::Compiled {
    let text = rules_text(name);
    assert_eq!(text.matches(from).count(), 1, "{from}");
    compile(parse_toml(&text.replace(from, to)).unwrap()).unwrap()
}

/// D37: a run whose fates the decision has no reading for is `not-read`,
/// never a guess: the place set with its same-as-default condition under
/// another id, over P8; the recall set with every two eligible records in
/// conflict, over L7-hit-beside-unverified's two; and, over L8-all-five,
/// the recall set with an abstain order broken in two, so no reason holds,
/// or with every reason under out-of-scope alone, so four share a rank.
#[test]
fn d37_a_run_the_decision_cannot_read_is_not_read() {
    let c = changed_set("place", "id = \"same-as-default\"", "id = \"as-default\"");
    let f = PlaceFacts::read(case_named("place", "P8").batch()).unwrap();
    let e = place_decision(&f, &place_run(&c, &f).unwrap()).unwrap_err();
    assert_eq!(e.code(), "not-read");
    assert!(e.to_string().contains("as-default"), "{e}");
    let c = changed_set(
        "recall",
        "[[conflict]]\n",
        "[[conflict]]\nid = \"one-eligible\"\npredicate = \"eligible\"\nkey = []\nmay_be_undecided = true\n\n[[conflict]]\n",
    );
    let batch = case_named("recall", "L7-hit-beside-unverified");
    let f = RecallFacts::read(batch.batch(), &shipped().decay.windows).unwrap();
    let e = recall_decision(&f, &recall_run(&c, &f).unwrap()).unwrap_err();
    assert_eq!(e.code(), "not-read");
    assert!(e.to_string().contains("eligible("), "{e}");
    let text = rules_text("recall");
    let undecided = |t: &str| t.replace("key = []\n", "key = []\nmay_be_undecided = true\n");
    let pair =
        "[[outranks]]\nhigher = \"abstain-unknown-terms\"\nlower = \"abstain-none-verified\"\n";
    assert_eq!(text.matches(pair).count(), 1);
    let start = text.find("[[outranks]]").unwrap();
    let mut star = text[..start].to_string();
    for lower in [
        "unknown-place",
        "unknown-terms",
        "none-verified",
        "no-match",
    ] {
        star.push_str(&format!(
            "[[outranks]]\nhigher = \"abstain-out-of-scope\"\nlower = \"abstain-{lower}\"\n\n"
        ));
    }
    let f = RecallFacts::read(
        case_named("recall", "L8-all-five").batch(),
        &shipped().decay.windows,
    )
    .unwrap();
    for (changed, why) in [
        (text.replace(pair, ""), "0 abstain reasons held"),
        (star, "no one order"),
    ] {
        let c = compile(parse_toml(&undecided(&changed)).unwrap()).unwrap();
        let e = recall_decision(&f, &recall_run(&c, &f).unwrap()).unwrap_err();
        assert_eq!(e.code(), "not-read");
        assert!(e.to_string().contains(why), "{e}");
    }
}

/// D38: each case of the grades vectors' `final.json` that names its
/// standing facts runs through the standing set compiled in to the
/// `demoted` and `disputed` of its standing, as `pneuma-grade`'s tests run
/// the file's text (grades contract, "Conformance").
#[test]
fn d38_the_grades_final_cases_run_through_the_standing_set() {
    let bytes = std::fs::read(root().join("spikes/vectors/grades/final.json")).unwrap();
    let json: Value = serde_json::from_slice(&bytes).unwrap();
    let set = &shipped().standing;
    let mut seen = 0;
    for case in json["cases"].as_array().unwrap() {
        let input = &case["input"];
        let (Some(facts), Some(target)) = (input.get("facts"), input.get("target")) else {
            continue;
        };
        let mut f = set.facts();
        for a in facts.as_array().unwrap() {
            f.insert(common::atom(a)).unwrap();
        }
        let held = pneuma_rules::run(&f).unwrap().held();
        let has = |p: &str| held.contains(&pneuma_rules::Atom::new([p, text(target)]));
        let standing = &input["standing"];
        assert_eq!(
            (has("demoted"), has("disputed")),
            (
                standing["demoted"].as_bool().unwrap(),
                standing["disputed"].as_bool().unwrap()
            ),
            "{}",
            text(&case["name"])
        );
        seen += 1;
    }
    assert_eq!(seen, 39);
}
