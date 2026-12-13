//! Subject walk vectors: the Rust engine gives the same fates as the reference.
//!
//! (`docs/contracts/subject-walk.md`): every case's rule set passes the checker,
//! and a Rust run's held atoms, undecided records and candidate fates match the
//! vectors written by `tools/make_subject_vectors.py`. The timeout cases, whose
//! names start with "T", also run from `spikes/subject-walk.toml` itself, so a
//! change to the spike's rules shows here.

// Reads vector files and the spike's rule set from disk.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::PathBuf;

use pneuma_rules::{check, compile, parse_toml, run, Atom};
use serde_json::{json, Value};

fn vector_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spikes/vectors/subject-walk")
}

fn read_json(name: &str) -> Value {
    let path = vector_dir().join(name);
    let value: Value =
        serde_json::from_slice(&std::fs::read(path).expect("vector file")).expect("vector JSON");
    assert_eq!(value["contract"], "subject-walk", "{name}");
    value
}

fn cases(name: &str) -> Vec<Value> {
    read_json(name)["cases"].as_array().expect("cases").clone()
}

fn name(case: &Value) -> &str {
    case["name"].as_str().expect("name")
}

fn text(case: &Value) -> String {
    case["input"]["rules"]
        .as_array()
        .expect("rules")
        .iter()
        .map(|line| format!("{}\n", line.as_str().expect("a line")))
        .collect()
}

fn atom(value: &Value) -> Atom {
    Atom::new(serde_json::from_value::<Vec<String>>(value.clone()).expect("an atom"))
}

fn atoms(value: &Value) -> Vec<Atom> {
    value
        .as_array()
        .map(|items| items.iter().map(atom).collect())
        .unwrap_or_default()
}

fn run_case(case: &Value) -> Value {
    run_text(case, &text(case))
}

fn run_text(case: &Value, rules: &str) -> Value {
    let rs = parse_toml(rules).unwrap_or_else(|e| panic!("{}: {e}", name(case)));
    assert!(check(&rs).is_empty(), "{}: lint findings", name(case));
    let compiled = compile(rs).unwrap_or_else(|e| panic!("{}: {e:?}", name(case)));
    let mut facts = compiled.facts();
    for a in atoms(&case["input"]["facts"]) {
        facts.insert(a).expect("valid fact");
    }
    match run(&facts) {
        Ok(r) => json!({"held": r.held(), "undecided": r.undecided(), "trace": r.trace()}),
        Err(e) => json!({"error": e}),
    }
}

fn spike_rules() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spikes/subject-walk.toml");
    std::fs::read_to_string(path).expect("subject-walk.toml")
}

/// The run a case expects, or its error; None for a case with neither, such
/// as a pass map check, which runs nothing.
fn expected_run(case: &Value) -> Option<Value> {
    if case["expect"].get("error").is_some() {
        Some(json!({"error": &case["expect"]["error"]}))
    } else {
        case["expect"].get("run").cloned()
    }
}

#[test]
fn subject_walk_toml_passes_the_checker() {
    let rs = parse_toml(&spike_rules()).expect("load subject-walk.toml");
    assert!(check(&rs).is_empty(), "subject-walk.toml has lint findings");
}

#[test]
fn the_spike_rule_file_decides_the_timeout_vectors() {
    let rules = spike_rules();
    for file in ["revisions.json", "passes.json"] {
        let mut ran = 0;
        for case in cases(file) {
            if !name(&case).starts_with('T') {
                continue;
            }
            let expect = expected_run(&case).expect("a timeout case runs");
            assert_eq!(run_text(&case, &rules), expect, "{}", name(&case));
            ran += 1;
        }
        assert!(ran >= 3, "{file}: only {ran} timeout cases");
    }
}

#[test]
fn every_subject_vector_run_matches_the_reference() {
    let mut seen = BTreeSet::new();
    for file in ["statuses.json", "revisions.json", "passes.json"] {
        for case in cases(file) {
            let got = run_case(&case);
            if let Some(expect) = expected_run(&case) {
                assert_eq!(got, expect, "{}", name(&case));
            }
            seen.insert(format!("{file}:{}", name(&case)));
        }
    }
    assert!(seen.len() >= 10, "only {} cases", seen.len());
}
