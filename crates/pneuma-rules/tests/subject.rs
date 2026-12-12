//! Subject walk vectors: the Rust engine gives the same fates as the reference.
//!
//! (`docs/contracts/subject-walk.md`): every case's rule set passes the checker,
//! and a Rust run's held atoms, undecided records and candidate fates match the
//! vectors written by `tools/make_subject_vectors.py`.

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
    let rs = parse_toml(&text(case)).unwrap_or_else(|e| panic!("{}: {e}", name(case)));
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

#[test]
fn subject_walk_toml_passes_the_checker() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spikes/subject-walk.toml");
    let text = std::fs::read_to_string(path).expect("subject-walk.toml");
    let rs = parse_toml(&text).expect("load subject-walk.toml");
    assert!(check(&rs).is_empty(), "subject-walk.toml has lint findings");
}

#[test]
fn every_subject_vector_run_matches_the_reference() {
    let mut seen = BTreeSet::new();
    for file in ["statuses.json", "revisions.json"] {
        for case in cases(file) {
            let got = run_case(&case);
            let expect = if case["expect"].get("error").is_some() {
                json!({"error": &case["expect"]["error"]})
            } else {
                case["expect"]["run"].clone()
            };
            assert_eq!(got, expect, "{}", name(&case));
            seen.insert(name(&case).to_string());
        }
    }
    assert!(seen.len() >= 10, "only {} cases", seen.len());
}
