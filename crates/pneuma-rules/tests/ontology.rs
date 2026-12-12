//! `docs/contracts/ontology.md` against `spikes/vectors/ontology/`: every
//! rule set the reference generates from a mapping set or a profile loads,
//! passes the checker with no lint, and holds in Rust what it holds in the
//! reference, snapshot by snapshot.

// Reads the vector files from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::PathBuf;

use pneuma_rules::{check, compile, parse_toml, run, Atom};
use serde_json::Value;

fn cases(file: &str) -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../spikes/vectors/ontology")
        .join(file);
    let value: Value =
        serde_json::from_slice(&std::fs::read(path).expect("vector file")).expect("vector JSON");
    assert_eq!(value["contract"], "ontology", "{file}");
    value["cases"].as_array().expect("cases").clone()
}

fn atom(value: &Value) -> Atom {
    Atom::new(serde_json::from_value::<Vec<String>>(value.clone()).expect("an atom"))
}

fn atoms(value: &Value) -> BTreeSet<Atom> {
    value.as_array().expect("atoms").iter().map(atom).collect()
}

/// Runs one generated rule set over each snapshot and compares what holds.
fn holds(name: &str, rules: &Value, snapshots: &Value, held: &Value) -> usize {
    let text: String = rules
        .as_array()
        .expect("rule lines")
        .iter()
        .map(|l| format!("{}\n", l.as_str().expect("a line")))
        .collect();
    let rs = parse_toml(&text).unwrap_or_else(|e| panic!("{name}: refused with {e}"));
    assert!(check(&rs).is_empty(), "{name}: lints {:?}", check(&rs));
    let compiled = compile(rs).unwrap_or_else(|e| panic!("{name}: not compiled: {e:?}"));
    let mut runs = 0;
    for (snapshot, facts) in snapshots.as_object().expect("snapshots") {
        let mut given = compiled.facts();
        for f in facts.as_array().expect("facts") {
            given.insert(atom(f)).unwrap();
        }
        let got = run(&given)
            .unwrap_or_else(|e| panic!("{name}/{snapshot}: {e}"))
            .held();
        assert_eq!(got, atoms(&held[snapshot]), "{name}/{snapshot}");
        runs += 1;
    }
    runs
}

#[test]
fn generated_mapping_rule_sets_hold_the_same_in_rust() {
    let mut runs = 0;
    for case in cases("mappings.json") {
        let name = case["name"].as_str().unwrap();
        let expect = &case["expect"];
        if expect.is_null() || expect["rules"].is_null() {
            continue;
        }
        runs += holds(
            name,
            &expect["rules"],
            &case["input"]["snapshots"],
            &expect["held"],
        );
    }
    assert_eq!(runs, 11);
}

#[test]
fn profile_rule_sets_over_admitted_reports_hold_the_same_in_rust() {
    let mut runs = 0;
    for case in cases("reports.json") {
        let name = case["name"].as_str().unwrap();
        let expect = &case["expect"];
        if expect.is_null() || expect.get("rules").is_none() {
            continue;
        }
        runs += holds(
            name,
            &expect["rules"],
            &case["input"]["snapshots"],
            &expect["held"],
        );
    }
    assert_eq!(runs, 6);
}

#[test]
fn moving_an_assertion_between_nodes_changes_nothing_held() {
    let case = &cases("projections.json")[0];
    assert_eq!(case["name"], "J1-moved");
    let held = case["expect"]["held"].as_array().unwrap();
    assert_eq!(held[0], held[1]);
}
