//! Foundation step F3.3a against `spikes/vectors/decide/place.json`
//! (`docs/contracts/decide.md`, sections 1 and 3), through `pneuma-rules`
//! until `pneuma-decide` (F3.4) brings the builders and the decision to
//! Rust:
//!
//! - D1: the place set under `rules/` has the id and hash every decision
//!   names, and each case's facts give the run, its trace included, and the
//!   why-not answers the reference engine gave.
//! - D2: P10, each part of the set: the lints of its plain removal, and the
//!   cases its removal changes, judged on its repair when the checker
//!   refuses it (reason.md, reading 62).
//! - D5: each record's place and "also" entries in a decision are the
//!   `place` and `also` atoms the run holds, one each, and each claim's
//!   state, with the ids that decided it, is its candidate's fate in the
//!   run's trace (section 3.4).
//! - P11: every refusal code is a code of the contract's Code table, and
//!   each code of the table is some case's.

// Reads the shipped set, its vectors and its contract from disk, which the
// library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeSet;
use std::path::PathBuf;

use common::repaired;
use pneuma_rules::{check, compile, parse_toml, run, Atom, Compiled, Fate, Lint, RuleSet, Run};
use serde_json::{json, Value};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn place_set() -> RuleSet {
    let text = std::fs::read_to_string(repo().join("rules/place.toml")).unwrap();
    parse_toml(&text).unwrap_or_else(|e| panic!("rules/place.toml: refused with {e}"))
}

fn vectors() -> Vec<Value> {
    let path = repo().join("spikes/vectors/decide/place.json");
    let doc: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(doc["contract"], "decide");
    doc["cases"].as_array().unwrap().clone()
}

/// The cases the builders gave facts: every case but P10 and the refusals.
fn place_cases() -> Vec<Value> {
    vectors()
        .into_iter()
        .filter(|c| c["expect"].get("facts").is_some())
        .collect()
}

fn name(case: &Value) -> &str {
    case["name"].as_str().unwrap()
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap()
}

fn atom(v: &Value) -> Atom {
    Atom::new(v.as_array().unwrap().iter().map(|a| text(a).to_string()))
}

fn facts(case: &Value) -> Vec<Atom> {
    case["expect"]["facts"]
        .as_array()
        .unwrap()
        .iter()
        .map(atom)
        .collect()
}

fn run_of<'c>(c: &'c Compiled, case: &Value) -> Run<'c> {
    let mut f = c.facts();
    for fact in facts(case) {
        f.insert(fact.clone())
            .unwrap_or_else(|e| panic!("{}: {fact} refused with {e}", name(case)));
    }
    run(&f).unwrap_or_else(|e| panic!("{}: {e}", name(case)))
}

/// What X12 compares for a removal: the held atoms and undecided records,
/// or the error.
fn decided(c: &Compiled, facts: &[Atom]) -> Value {
    let mut f = c.facts();
    for fact in facts {
        f.insert(fact.clone()).unwrap();
    }
    match run(&f) {
        Err(error) => json!({"error": error}),
        Ok(r) => json!({"held": r.held(), "undecided": r.undecided()}),
    }
}

#[test]
fn each_place_case_runs_as_its_vector_says() {
    let c = compile(place_set()).unwrap();
    let all = place_cases();
    for case in &all {
        let at = name(case);
        let expect = &case["expect"];
        assert_eq!(
            expect["decision"]["set"],
            json!({"id": c.id(), "hash": c.hash()}),
            "{at}"
        );
        let r = run_of(&c, case);
        assert_eq!(json!(r), expect["run"], "{at}: run");
        let queries = case["input"]
            .get("why_not")
            .map(|q| q.as_array().unwrap().clone())
            .unwrap_or_default();
        let answers: Vec<Value> = queries
            .iter()
            .map(|q| json!(r.why_not(text(&q["rule"]), &atom(&q["head"]))))
            .collect();
        let want = expect
            .get("why_not")
            .map(|a| a.as_array().unwrap().clone())
            .unwrap_or_default();
        assert_eq!(answers, want, "{at}: why not");
    }
    // Contract, "Cases": P1 to P9 and their variants, every case with a
    // batch the builders accept.
    assert_eq!(all.len(), 42);
    for id in 1..=9 {
        let id = format!("P{id}");
        assert!(
            all.iter()
                .any(|c| name(c) == id || name(c).starts_with(&format!("{id}-"))),
            "no case covers {id}"
        );
    }
}

/// A claim's state and the ids that decided it, from its candidate's fate
/// (contract, section 3.4): a refusal whatever else overturned it, then a
/// retraction, then a later claim, then the default address.
fn state_of(fate: Fate, by: &[String]) -> (&'static str, Vec<String>) {
    let named = |id: &str| by.iter().any(|b| b == id);
    let state = match fate {
        Fate::Held => "in_force",
        Fate::Outranked => "outranked",
        Fate::Overturned if named("closed") || named("other-session") => "refused",
        Fate::Overturned if named("retracted") => "retracted",
        Fate::Overturned if named("replaced") => "replaced",
        Fate::Overturned if named("same-as-default") => "same_as_default",
        _ => panic!("no state for {fate} by {by:?}"),
    };
    (state, by.to_vec())
}

#[test]
fn each_decision_is_read_from_the_run() {
    let c = compile(place_set()).unwrap();
    let mut states = BTreeSet::new();
    for case in place_cases() {
        let at = name(&case);
        let r = run_of(&c, &case);
        let held = r.held();
        let decision = &case["expect"]["decision"];
        let records = decision["records"].as_array().unwrap();
        for p in ["place", "also"] {
            assert_eq!(
                held.iter().filter(|a| a.predicate() == p).count(),
                records.len(),
                "{at}: one {p} per record"
            );
        }
        for rec in records {
            let place = Atom::new(
                ["place", "record", "place", "source", "claim"]
                    .iter()
                    .enumerate()
                    .map(|(i, k)| if i == 0 { "place" } else { text(&rec[*k]) }.to_string()),
            );
            assert!(held.contains(&place), "{at}: {place}");
            let also = Atom::new(
                ["also", "record", "also_act", "also_source"]
                    .iter()
                    .enumerate()
                    .map(|(i, k)| if i == 0 { "also" } else { text(&rec[*k]) }.to_string()),
            );
            assert!(held.contains(&also), "{at}: {also}");
        }
        let batch = &case["input"]["batch"];
        let claims = decision["claims"].as_array().unwrap();
        assert_eq!(
            claims.len(),
            batch["claims"].as_array().unwrap().len(),
            "{at}"
        );
        for got in claims {
            let id = text(&got["claim"]);
            let claim = batch["claims"]
                .as_array()
                .unwrap()
                .iter()
                .find(|k| text(&k["id"]) == id)
                .unwrap();
            let (rule, head) = match claim["address"].as_array().unwrap().first() {
                None => (
                    "also-by-person",
                    vec!["also", text(&claim["record"]), id, "person"],
                ),
                Some(address) => {
                    let source = text(&claim["source"]);
                    (
                        if source == "person" {
                            "by-person"
                        } else {
                            "by-model"
                        },
                        vec!["place", text(&claim["record"]), text(address), source, id],
                    )
                }
            };
            let head = Atom::new(head.into_iter().map(String::from));
            let found: Vec<_> = r
                .trace()
                .stages
                .iter()
                .flat_map(|s| &s.candidates)
                .filter(|k| k.rule == rule && k.head == head)
                .collect();
            assert_eq!(found.len(), 1, "{at}: {rule} {head}");
            let (state, by) = state_of(found[0].fate, &found[0].by);
            states.insert(state);
            assert_eq!(
                json!({"claim": id, "state": state, "by": by}),
                *got,
                "{at}: {id}"
            );
        }
    }
    // Every state of the contract's State table is some case's.
    assert_eq!(states.len(), 6, "{states:?}");
}

#[test]
fn removing_each_part_changes_the_cases_p10_names() {
    let rs = place_set();
    let c = compile(rs.clone()).unwrap();
    let all: Vec<(String, Vec<Atom>)> = place_cases()
        .iter()
        .map(|k| (name(k).to_string(), facts(k)))
        .collect();
    let base: Vec<Value> = all.iter().map(|(_, f)| decided(&c, f)).collect();
    let p10 = vectors()
        .into_iter()
        .find(|k| name(k) == "P10")
        .expect("P10");
    let want = p10["expect"]["parts"].as_array().unwrap();
    let parts = rs.parts();
    assert_eq!(parts.len(), 17);
    assert_eq!(parts.len(), want.len());
    for (part, w) in parts.iter().zip(want) {
        assert_eq!(part.to_string(), text(&w["part"]));
        let lints: BTreeSet<Lint> = check(&rs.without(part)).iter().map(|f| f.lint).collect();
        let lints: Vec<&str> = Lint::ALL
            .into_iter()
            .filter(|l| lints.contains(l))
            .map(Lint::code)
            .collect();
        assert_eq!(json!(lints), w["lints"], "{part}");
        let less = repaired(&rs, part);
        let changes: Vec<&str> = all
            .iter()
            .zip(&base)
            .filter(|((_, f), b)| decided(&less, f) != **b)
            .map(|((n, _), _)| n.as_str())
            .collect();
        assert!(!changes.is_empty(), "{part} changes no case");
        assert_eq!(json!(changes), w["changes"], "{part}");
    }
}

/// The codes in the first column of the contract's Code table, in order.
fn contract_codes() -> Vec<String> {
    let text = std::fs::read_to_string(repo().join("docs/contracts/decide.md")).unwrap();
    let rows: Vec<Vec<&str>> = text
        .lines()
        .skip_while(|line| !line.starts_with("| Code |"))
        .take_while(|line| line.starts_with('|'))
        .map(|line| line.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert!(rows.len() > 2, "no Code table");
    rows[2..]
        .iter()
        .map(|row| row[0].trim_matches('`').to_string())
        .collect()
}

#[test]
fn each_refusal_gives_codes_of_the_contract() {
    let codes = contract_codes();
    let mut seen = BTreeSet::new();
    let mut refusals = 0;
    for case in vectors() {
        let Some(refused) = case["expect"].get("refused") else {
            continue;
        };
        refusals += 1;
        let refused = refused.as_array().unwrap();
        assert!(!refused.is_empty(), "{}", name(&case));
        for p in refused {
            let code = text(&p["code"]);
            assert!(codes.iter().any(|c| c == code), "{}: {code}", name(&case));
            assert!(text(&p["where"]).starts_with('/'), "{}", name(&case));
            seen.insert(code.to_string());
        }
        assert!(name(&case).starts_with("P11-"), "{}", name(&case));
    }
    assert_eq!(seen.len(), codes.len(), "{seen:?}");
    assert_eq!(refusals, 20);
}
