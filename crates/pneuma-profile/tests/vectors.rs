//! Foundation step F2.2 against `spikes/vectors/profile/`
//! (`docs/contracts/profile.md`, tests T1 to T16):
//!
//! - `objects.json`: every O case's record seals to its canonical bytes
//!   and id, which CER accepts and computes alike, has its lane, and comes
//!   back unchanged from the profile check; O10 is the kinds' table.
//! - `bad.json`: every B case gives exactly its problems, and with any one
//!   rule left out, exactly those less that rule's.
//! - `at.json`, `periods.json`, `lanes.json` and `idem.json`: every `at`,
//!   period, day, lane, message and key, or the key's error.
//! - The contract itself: `ProfileRule::ALL` lists its codes in the order of
//!   section 5's table.

// Reads the vector files, the schema files and the contract from disk,
// which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeSet;

use common::{
    carried, cases, cer, hex, name, read_json, record_named, records, root, unhex, Scratch,
};
use pneuma_evidence::canon;
use pneuma_evidence::json::{self, Value as Cer};
use pneuma_evidence::object;
use pneuma_evidence::time;
use pneuma_log::lane_of;
use pneuma_profile::{
    check_profile, check_profile_without, day_of, deterministic_at, idem_key, idem_message,
    period_of, seal, to_object, Content, Data, Delivery, IdemParts, Kind, ProfileRule, FORMATS,
    LABELS, PROFILE, SERVICE, SYSTEM,
};
use serde_json::Value;

fn sealed_ids() -> Vec<(String, String)> {
    records()
        .iter()
        .map(|(n, r, _)| (n.clone(), seal(r).unwrap().0.as_str().to_string()))
        .collect()
}

fn id_of(case: &str) -> String {
    seal(&record_named(case)).unwrap().0.as_str().to_string()
}

#[test]
fn t1_t2_every_record_seals_to_its_bytes_and_id_and_comes_back_unchanged() {
    let all = records();
    assert_eq!(all.len(), 48);
    for (n, r, expect) in &all {
        let (id, bytes) = seal(r).unwrap_or_else(|e| panic!("{n}: {e}"));
        let text = String::from_utf8(bytes.clone()).unwrap();
        assert_eq!(text, expect["canonical"].as_str().unwrap(), "{n}");
        assert_eq!(id.as_str(), expect["id"].as_str().unwrap(), "{n}");
        // CER accepts the bytes and computes the same id from them.
        let checked = object::check(&bytes).unwrap_or_else(|e| panic!("{n}: {e}"));
        assert_eq!(checked.id, id.as_str(), "{n}");
        assert_eq!(object::compute_id(&checked.value), id.as_str(), "{n}");
        // The profile check finds nothing and gives the record back.
        assert_eq!(check_profile(&checked.value).as_ref(), Ok(r), "{n}");
        // The object without its id is to_object's.
        assert_eq!(
            canon::canonicalize(&to_object(r)),
            canon::canonicalize(&checked.value.without("id")),
            "{n}"
        );
        // Its lane, through CER's lane_of and the kind's.
        let lane = expect["lane"].as_str().unwrap();
        assert_eq!(lane_of(&checked.value), lane, "{n}");
        assert_eq!(r.kind.lane(), lane, "{n}");
    }
}

#[test]
fn t3_t4_t16_the_kinds_table_and_constants_are_o10s() {
    let o10 = cases("objects.json")
        .into_iter()
        .find(|c| name(c) == "O10-kinds")
        .unwrap();
    let e = &o10["expect"];
    assert_eq!(e["profile"], PROFILE);
    assert_eq!(e["system"], SYSTEM);
    assert_eq!(e["service"], SERVICE);
    assert_eq!(e["formats"], serde_json::json!(FORMATS));
    assert_eq!(e["labels"], serde_json::json!(LABELS));
    let kinds = e["kinds"].as_array().unwrap();
    assert_eq!(kinds.len(), Kind::ALL.len());
    assert_eq!(Kind::ALL.len(), 25);
    let schemas = root().join(o10["input"]["schemas"].as_str().unwrap());
    for (row, kind) in kinds.iter().zip(Kind::ALL) {
        assert_eq!(row["kind"], kind.name());
        assert_eq!(Kind::from_name(kind.name()), Some(kind));
        assert_eq!(row["schema_ref"], kind.schema_ref(), "{kind}");
        assert_eq!(row["schema_hash"], kind.schema_hash(), "{kind}");
        assert_eq!(row["lane"], kind.lane(), "{kind}");
        let names = |items: Vec<&'static str>| serde_json::json!(items);
        assert_eq!(
            row["subject"],
            names(kind.subjects().iter().map(|s| s.name()).collect())
        );
        assert_eq!(
            row["actors"],
            names(kind.actors().iter().map(|a| a.name()).collect())
        );
        assert_eq!(row["content"], kind.content().name(), "{kind}");
        assert_eq!(row["at"], kind.at().name(), "{kind}");
        assert_eq!(row["prev"], kind.prev().name(), "{kind}");
        // The file on disk is the one compiled in, and its hash CER's.
        let bytes = std::fs::read(schemas.join(format!("{kind}@1.json"))).unwrap();
        assert_eq!(bytes, kind.schema_file(), "{kind}");
        assert_eq!(
            pneuma_evidence::api::file_hash(&bytes),
            kind.schema_hash(),
            "{kind}"
        );
    }
    assert_eq!(Kind::from_name("memo"), None);
    // One lane per kind.
    let lanes: BTreeSet<&str> = Kind::ALL.iter().map(|k| k.lane()).collect();
    assert_eq!(lanes.len(), 25);
}

#[test]
#[allow(clippy::disallowed_types)] // runs git, which the library never does
fn git_never_converts_a_schema_files_line_endings() {
    // Each schema file's bytes are hashed into every id of its kind, so a
    // checkout with core.autocrlf set must still hold them as committed.
    // The committed .gitattributes is read by git in a repository of its
    // own, so the test holds in a copy without .git, as cargo-mutants
    // makes, and no one's own git settings take part.
    let dir = Scratch::new("attributes");
    std::fs::copy(root().join(".gitattributes"), dir.0.join(".gitattributes")).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&dir.0)
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("HOME", &dir.0)
            .env("XDG_CONFIG_HOME", &dir.0)
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    git(&["init", "-q"]);
    for kind in Kind::ALL {
        let path = format!("schemas/pneuma/{kind}@1.json");
        assert_eq!(
            git(&["check-attr", "text", "--", &path]),
            format!("{path}: text: unset\n")
        );
    }
    // Only the schemas: a file elsewhere keeps git's own handling.
    assert_eq!(
        git(&["check-attr", "text", "--", "docs/design.md"]),
        "docs/design.md: text: unspecified\n"
    );
}

#[test]
fn t5_zeros_empties_and_ten_stay_strings() {
    let zero = record_named("O2-grade-zero");
    let Content::Inline(inline) = &zero.content else {
        panic!("a grade is inline")
    };
    assert_eq!(
        inline.get("counts").unwrap().get("adaptation"),
        Some(&Data::text("0"))
    );
    assert_eq!(inline.get("product"), Some(&Data::text("0/1")));
    let empty = record_named("O2-use-empty");
    let Content::Inline(inline) = &empty.content else {
        panic!("a use is inline")
    };
    assert_eq!(inline.get("hits"), Some(&Data::List(Vec::new())));
    let ten = record_named("O5-ten");
    let (_, bytes) = seal(&ten).unwrap();
    let text = String::from_utf8(bytes.clone()).unwrap();
    assert!(text.contains("\"constraint\":\"10\""), "{text}");
    let back = check_profile(&object::check(&bytes).unwrap().value).unwrap();
    let Content::Inline(inline) = &back.content else {
        panic!("a grade is inline")
    };
    assert_eq!(
        inline.get("counts").unwrap().get("constraint"),
        Some(&Data::text("10"))
    );
    // Each of O2's records has its own id.
    let ids: BTreeSet<String> = ["O2-grade-zero", "O2-use-empty", "O2-stamp-empty"]
        .into_iter()
        .map(id_of)
        .collect();
    assert_eq!(ids.len(), 3);
}

#[test]
fn t6_a_full_stamp_seals_and_rule_set_records_carry_the_sets_hash() {
    let full = record_named("O3-full-stamp");
    assert!(seal(&full).is_ok());
    let o7 = cases("objects.json")
        .into_iter()
        .find(|c| name(c) == "O7-decay")
        .unwrap();
    let hash = o7["expect"]["hash"].as_str().unwrap();
    for case in ["O1-rules", "O7-decay"] {
        let r = record_named(case);
        let Content::RuleSet(set) = &r.content else {
            panic!("{case}: a rule set")
        };
        assert_eq!(canon::digest(set), hash, "{case}");
        assert_eq!(r.data.get("hash"), Some(&Data::text(hash)), "{case}");
        let obj = to_object(&r);
        assert_eq!(
            obj.get("content").unwrap().get("hash"),
            Some(&Cer::String(hash.into()))
        );
    }
}

#[test]
fn t7_each_field_change_has_its_own_id() {
    let ids: BTreeSet<String> = sealed_ids()
        .into_iter()
        .filter(|(n, _)| n.starts_with("O6-"))
        .map(|(_, id)| id)
        .collect();
    assert_eq!(ids.len(), 10);
}

#[test]
fn t8_a_capture_delivered_twice_is_two_objects_and_an_event_derived_twice_is_one() {
    assert_ne!(id_of("O8-first"), id_of("O8-second"));
    let first = seal(&record_named("O9-first")).unwrap();
    let second = seal(&record_named("O9-second")).unwrap();
    assert_eq!(first, second);
    assert_ne!(id_of("O9-later-read"), first.0.as_str());
    // O4: a grade that replaces O1-grade names its id in prev.
    let replaces = record_named("O4-grade-replaces");
    assert_eq!(replaces.prev.len(), 1);
    assert_eq!(replaces.prev[0].as_str(), id_of("O1-grade"));
}

/// A B case: its name, its object as CER parses it, and its expected
/// problems as (code, pointer).
type BadCase = (String, Cer, Vec<(String, String)>);

/// Each B case.
fn bad_cases() -> Vec<BadCase> {
    cases("bad.json")
        .iter()
        .map(|c| {
            let text = c["input"]["object"].as_str().unwrap();
            let problems = c["expect"]["problems"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| {
                    (
                        p["error"].as_str().unwrap().to_string(),
                        p["where"].as_str().unwrap().to_string(),
                    )
                })
                .collect();
            (
                name(c).to_string(),
                json::parse(text.as_bytes()).unwrap(),
                problems,
            )
        })
        .collect()
}

fn pairs(problems: &[pneuma_profile::Problem]) -> Vec<(String, String)> {
    problems
        .iter()
        .map(|p| (p.code().to_string(), p.pointer.clone()))
        .collect()
}

#[test]
fn t9_every_bad_case_gives_exactly_its_problems() {
    let bad = bad_cases();
    assert_eq!(bad.len(), 75);
    for (n, object, want) in &bad {
        // CER accepts the sealed object: the profile check alone refuses it.
        let sealed = object::seal(object);
        object::check_value(sealed.clone()).unwrap_or_else(|e| panic!("{n}: CER refuses: {e}"));
        for v in [object, &sealed] {
            let got = check_profile(v).expect_err(n);
            assert_eq!(&pairs(&got), want, "{n}");
        }
    }
    // The four negative cases of foundation 5.1.
    for (case, code) in [
        ("B17-boolean-count", "json-boolean"),
        ("B16-number-seq", "json-number"),
        ("B18-wrong-type", "wrong-type"),
        ("B19-empty-value", "empty-value"),
    ] {
        let (_, _, want) = bad.iter().find(|(n, _, _)| n == case).unwrap();
        assert_eq!(want.len(), 1, "{case}");
        assert_eq!(want[0].0, code, "{case}");
    }
}

#[test]
fn t10_leaving_out_a_rule_drops_only_its_reports_and_passes_its_own_case() {
    let bad = bad_cases();
    for (i, rule) in ProfileRule::ALL.into_iter().enumerate() {
        for (n, object, want) in &bad {
            let less: Vec<(String, String)> = want
                .iter()
                .filter(|p| p.0 != rule.code())
                .cloned()
                .collect();
            assert_eq!(
                pairs(&check_profile_without(object, rule)),
                less,
                "{n} without {rule}"
            );
        }
        // The B case numbered as the rule has it as its only code, and
        // passes without it.
        let prefix = format!("B{}-", i + 1);
        let own: Vec<_> = bad
            .iter()
            .filter(|(n, _, _)| n.starts_with(&prefix))
            .collect();
        assert!(!own.is_empty(), "{rule}");
        for (n, object, want) in own {
            assert!(want.iter().all(|p| p.0 == rule.code()), "{n}");
            assert!(check_profile_without(object, rule).is_empty(), "{n}");
        }
        for (n, r, _) in records() {
            assert!(
                check_profile_without(&to_object(&r), rule).is_empty(),
                "{n}"
            );
        }
    }
}

#[test]
fn t12_every_deterministic_at() {
    for case in cases("at.json") {
        let read = time::parse(case["input"]["read"].as_str().unwrap()).unwrap();
        let prevs: Vec<_> = case["input"]["prevs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| time::parse(p.as_str().unwrap()).unwrap())
            .collect();
        assert_eq!(
            deterministic_at(read, &prevs),
            case["expect"]["at"].as_str().unwrap(),
            "{}",
            name(&case)
        );
    }
}

#[test]
fn t13_every_period_and_day() {
    let all = cases("periods.json");
    assert_eq!(all.len(), 14);
    for case in all {
        let t = time::parse(case["input"]["at"].as_str().unwrap()).unwrap();
        let e = &case["expect"];
        let n = name(&case);
        assert_eq!(t.secs.to_string(), e["secs"].as_str().unwrap(), "{n}");
        assert_eq!(t.nanos.to_string(), e["nanos"].as_str().unwrap(), "{n}");
        assert_eq!(
            period_of(t).to_string(),
            e["period"].as_str().unwrap(),
            "{n}"
        );
        assert_eq!(day_of(t).to_string(), e["day"].as_str().unwrap(), "{n}");
    }
}

#[test]
fn t14_every_lane() {
    for case in cases("lanes.json") {
        let input = &case["input"];
        let ext: serde_json::Map<String, Value> = input["ext_keys"]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| (k.as_str().unwrap().to_string(), serde_json::json!({})))
            .collect();
        let object = serde_json::json!({
            "op": input["op"],
            "schema": {"ref": input["schema_ref"]},
            "ext": ext,
        });
        let lane = case["expect"]["lane"].as_str().unwrap();
        assert_eq!(lane_of(&cer(&object)), lane, "{}", name(&case));
        if let Some(kind) = name(&case).strip_prefix("L1-") {
            assert_eq!(Kind::from_name(kind).unwrap().lane(), lane);
        }
    }
}

#[test]
fn t15_every_idempotency_key() {
    let all = cases("idem.json");
    assert_eq!(all.len(), 19);
    for case in all {
        let n = name(&case);
        let input = &case["input"];
        let id_key = unhex(input["id_key_hex"].as_str().unwrap());
        let client = input["client"].as_str().unwrap();
        let session = carried(&input["session"]);
        let (turn, prompt, delivery);
        let parts = match input["form"].as_str().unwrap() {
            "turn" => {
                turn = carried(&input["turn"]);
                let d = &input["delivery"];
                delivery = match d.get("event") {
                    Some(event) => (true, carried(event)),
                    None => (false, unhex(d["witness_hex"].as_str().unwrap())),
                };
                IdemParts::Turn {
                    client,
                    session: &session,
                    turn: &turn,
                    path: input["path"].as_str().unwrap(),
                    delivery: if delivery.0 {
                        Delivery::Event(&delivery.1)
                    } else {
                        Delivery::Witness(&delivery.1)
                    },
                }
            }
            "prompt" => {
                prompt = carried(&input["prompt"]);
                IdemParts::Prompt {
                    client,
                    session: &session,
                    prompt: &prompt,
                }
            }
            other => panic!("{n}: form {other}"),
        };
        match case.get("error") {
            Some(code) => {
                let got = idem_key(&id_key, &parts).expect_err(n);
                assert_eq!(got.code(), code.as_str().unwrap(), "{n}");
            }
            None => {
                let e = &case["expect"];
                assert_eq!(hex(&idem_message(&parts).unwrap()), e["message_hex"], "{n}");
                assert_eq!(idem_key(&id_key, &parts).unwrap(), e["key"], "{n}");
            }
        }
    }
}

#[test]
fn the_contract_lists_the_rules_in_their_order() {
    let text = std::fs::read_to_string(root().join("docs/contracts/profile.md")).unwrap();
    let rows: Vec<(usize, String)> = text
        .lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let number = cells.get(1)?.parse().ok()?;
            let code = cells.get(2)?.strip_prefix('`')?.strip_suffix('`')?;
            Some((number, code.to_string()))
        })
        .collect();
    let want: Vec<(usize, String)> = ProfileRule::ALL
        .iter()
        .enumerate()
        .map(|(i, r)| (i + 1, r.code().to_string()))
        .collect();
    assert_eq!(rows, want);
    for rule in ProfileRule::ALL {
        assert_eq!(ProfileRule::from_name(rule.code()), Some(rule));
        assert_eq!(rule.to_string(), rule.code());
    }
    // Every code the vectors name is one of the crate's.
    let mut named = BTreeSet::new();
    for c in read_json("bad.json")["cases"].as_array().unwrap() {
        for p in c["expect"]["problems"].as_array().unwrap() {
            named.insert(p["error"].as_str().unwrap().to_string());
        }
    }
    let codes: BTreeSet<String> = ProfileRule::ALL
        .iter()
        .map(|r| r.code().to_string())
        .collect();
    assert_eq!(named, codes);
}
