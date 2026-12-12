//! The project's own plans and ticket records on the Rust engine.
//!
//! `development/tools/plan_walk.py --emit target/plan-sets` translates every
//! epic plan, and every ticket record's walk, into a rule set and runs it on
//! the reference engine. This test runs each set in Rust and requires the
//! same held atoms. Plans change whenever a task completes, so the sets are
//! written fresh in CI rather than committed, and the test is ignored unless
//! asked for: `cargo test -p pneuma-rules --release --test plans -- --ignored`.

// Reads the emitted files from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::PathBuf;

use pneuma_rules::{check, compile, parse_toml, run, Atom};
use serde_json::Value;

fn atom(value: &Value) -> Atom {
    Atom::new(serde_json::from_value::<Vec<String>>(value.clone()).expect("an atom"))
}

#[test]
#[ignore = "needs plan_walk --emit target/plan-sets first"]
fn every_plan_and_record_holds_the_same_in_rust() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/plan-sets");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}; run plan_walk --emit first", dir.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no plan sets in {}", dir.display());
    let (mut plans, mut records) = (0, 0);
    for file in files {
        let value: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        for set in value["sets"].as_array().expect("sets") {
            let name = format!("{}/{}", file.display(), set["name"].as_str().unwrap());
            let rs = parse_toml(set["rules"].as_str().unwrap())
                .unwrap_or_else(|e| panic!("{name}: refused with {e}"));
            assert!(check(&rs).is_empty(), "{name}: lints {:?}", check(&rs));
            let compiled = compile(rs).unwrap_or_else(|e| panic!("{name}: not compiled: {e:?}"));
            let mut given = compiled.facts();
            for f in set["facts"].as_array().unwrap() {
                given.insert(atom(f)).unwrap();
            }
            let got = run(&given).unwrap_or_else(|e| panic!("{name}: {e}")).held();
            let want: BTreeSet<Atom> = set["held"].as_array().unwrap().iter().map(atom).collect();
            assert_eq!(got, want, "{name}");
            if set["name"].as_str().unwrap().starts_with("record-") {
                records += 1;
            } else {
                plans += 1;
            }
        }
    }
    assert!(plans > 0, "no plan among the sets ({records} records)");
}
