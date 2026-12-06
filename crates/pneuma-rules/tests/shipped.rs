//! Foundation step F1.5: the six draft rule sets under `rules/`
//! (`docs/contracts/reason.md`, section 9).
//!
//! - Each set loads, passes the checker and carries the id
//!   `pneuma-rules-<name>/0`.
//! - Each hand-written case in `tests/cases/` (P, V, W, L and N of
//!   foundation 5.4) holds exactly the atoms it lists and leaves nothing
//!   undecided, and each why-not query gets its answer.
//! - Removing any one rule, overturn condition, conflict or outranking pair
//!   changes the lints, or the held atoms, undecided records or error of
//!   some case (contract 7.1, X12).
//! - No order of any list changes a set's hash or any case's run, trace
//!   and why-not answers included: each list alone in every order or in
//!   seeded orders (contract, reading 32), and every list at once.
//! - The decay windows, the evidence set's quote rule and taint sources and
//!   the place set's type list are the design's.

// Reads the shipped sets and their cases from disk, which the library never
// does.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use common::{orders, permuted, render, shuffle_every_list, Spec, Stream, AT_ONCE};
use pneuma_rules::{
    check, compile, hash, parse_toml, run, Atom, Compiled, Param, RuleSet, WhyNot, ENGINE_ID,
};
use serde_json::{json, Value};

/// The sets F1.5 drafts, by file name.
const SETS: [&str; 6] = ["decay", "evidence", "links", "place", "recall", "standing"];

/// The sets with hand-written cases: every set but the decay windows, which
/// hold parameters only.
const WITH_CASES: [&str; 5] = ["evidence", "links", "place", "recall", "standing"];

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn load(name: &str) -> RuleSet {
    let path = repo().join("rules").join(format!("{name}.toml"));
    let text = std::fs::read_to_string(path).expect("a shipped set");
    parse_toml(&text).unwrap_or_else(|e| panic!("{name}: refused with {e}"))
}

fn compiled(name: &str) -> Compiled {
    compile(load(name)).unwrap_or_else(|f| panic!("{name}: {f:?}"))
}

/// A why-not query and the answer it must get: its reason, and for
/// `refused` each candidate's fate and the ids that decided it, for
/// `missing` the atoms.
#[derive(Clone)]
struct Query {
    rule: String,
    head: Atom,
    reason: String,
    fates: Vec<Vec<String>>,
    missing: Vec<Atom>,
}

/// One hand-written case: the facts, every atom the run must hold, and the
/// why-not queries.
#[derive(Clone)]
struct Case {
    name: String,
    facts: Vec<Atom>,
    held: BTreeSet<Atom>,
    why_not: Vec<Query>,
}

fn strings(v: &toml::Value) -> Vec<String> {
    v.as_array()
        .expect("a list")
        .iter()
        .map(|s| s.as_str().expect("a string").to_string())
        .collect()
}

fn keys_of(table: &toml::Table, allowed: &[&str], at: &str) {
    for key in table.keys() {
        assert!(
            allowed.contains(&key.as_str()),
            "{at}: unknown member {key}"
        );
    }
}

/// A set's cases, with each `@name` argument read as `ids.name`.
fn cases(name: &str) -> Vec<Case> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/cases")
        .join(format!("{name}.toml"));
    let doc: toml::Table = toml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    keys_of(&doc, &["ids", "case"], name);
    let ids: BTreeMap<&str, &str> = doc["ids"]
        .as_table()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str().unwrap()))
        .collect();
    let atom = |v: &toml::Value| {
        Atom::new(strings(v).into_iter().map(|a| {
            match a.strip_prefix('@') {
                Some(id) => ids
                    .get(id)
                    .unwrap_or_else(|| panic!("no id {id}"))
                    .to_string(),
                None => a,
            }
        }))
    };
    let atoms = |v: Option<&toml::Value>| -> Vec<Atom> {
        v.map(|v| v.as_array().unwrap().iter().map(atom).collect())
            .unwrap_or_default()
    };
    doc["case"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let c = c.as_table().unwrap();
            let case_name = c["name"].as_str().unwrap().to_string();
            keys_of(
                c,
                &["name", "about", "facts", "held", "why_not"],
                &case_name,
            );
            let why_not = c
                .get("why_not")
                .map(|qs| qs.as_array().unwrap().as_slice())
                .unwrap_or_default()
                .iter()
                .map(|q| {
                    let q = q.as_table().unwrap();
                    keys_of(
                        q,
                        &["rule", "head", "reason", "fates", "missing"],
                        &case_name,
                    );
                    Query {
                        rule: q["rule"].as_str().unwrap().to_string(),
                        head: atom(&q["head"]),
                        reason: q["reason"].as_str().unwrap().to_string(),
                        fates: q
                            .get("fates")
                            .map(|f| f.as_array().unwrap().iter().map(strings).collect())
                            .unwrap_or_default(),
                        missing: atoms(q.get("missing")),
                    }
                })
                .collect();
            Case {
                facts: atoms(c.get("facts")),
                held: atoms(c.get("held")).into_iter().collect(),
                why_not,
                name: case_name,
            }
        })
        .collect()
}

fn facts_of<'c>(c: &'c Compiled, case: &Case) -> pneuma_rules::Facts<'c> {
    let mut facts = c.facts();
    for fact in &case.facts {
        facts
            .insert(fact.clone())
            .unwrap_or_else(|e| panic!("{}: {fact} refused with {e}", case.name));
    }
    facts
}

/// Everything a case's run gives: the run with its trace, or its error, and
/// the answer to each why-not query.
fn outcome(c: &Compiled, case: &Case) -> Value {
    match run(&facts_of(c, case)) {
        Err(error) => json!({"error": error}),
        Ok(r) => {
            let why_not: Vec<Value> = case
                .why_not
                .iter()
                .map(|q| json!(r.why_not(&q.rule, &q.head)))
                .collect();
            json!({"run": r, "why_not": why_not})
        }
    }
}

/// What the rules decide in a case, as X12 compares a removal: the held
/// atoms and undecided records, or the error.
fn decided(c: &Compiled, case: &Case) -> Value {
    match run(&facts_of(c, case)) {
        Err(error) => json!({"error": error}),
        Ok(r) => json!({"held": r.held(), "undecided": r.undecided()}),
    }
}

#[test]
fn rules_holds_the_six_sets_and_each_passes_the_checker() {
    let mut found: Vec<String> = std::fs::read_dir(repo().join("rules"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    found.sort();
    let want: Vec<String> = SETS.iter().map(|s| format!("{s}.toml")).collect();
    assert_eq!(found, want);
    for name in SETS {
        let rs = load(name);
        assert_eq!(rs.id(), format!("pneuma-rules-{name}/0"));
        assert_eq!(rs.engine(), ENGINE_ID);
        assert_eq!(check(&rs), [], "{name}");
        let c = compile(rs.clone()).unwrap();
        assert_eq!(c.hash(), hash(&rs), "{name}");
    }
}

#[test]
fn each_case_holds_what_the_design_says() {
    let mut reasons = BTreeSet::new();
    for name in WITH_CASES {
        let c = compiled(name);
        let all = cases(name);
        assert!(!all.is_empty(), "{name}");
        let names: BTreeSet<&str> = all.iter().map(|k| k.name.as_str()).collect();
        assert_eq!(names.len(), all.len(), "{name}: a case named twice");
        for case in &all {
            let at = format!("{name} {}", case.name);
            let r = run(&facts_of(&c, case)).unwrap_or_else(|e| panic!("{at}: {e}"));
            assert_eq!(r.held(), case.held, "{at}: held");
            assert!(r.undecided().is_empty(), "{at}: undecided");
            for q in &case.why_not {
                let got = r.why_not(&q.rule, &q.head);
                reasons.insert(got.code());
                assert_eq!(got.code(), q.reason, "{at}: why not {} {}", q.rule, q.head);
                match got {
                    WhyNot::Refused { candidates } => {
                        let fates: Vec<Vec<String>> = candidates
                            .iter()
                            .map(|k| {
                                std::iter::once(k.fate.code().to_string())
                                    .chain(k.by.iter().cloned())
                                    .collect()
                            })
                            .collect();
                        assert_eq!(fates, q.fates, "{at}: why not {}", q.rule);
                        assert!(q.missing.is_empty(), "{at}");
                    }
                    WhyNot::Missing { atoms } => {
                        assert_eq!(atoms, q.missing, "{at}: why not {}", q.rule);
                        assert!(q.fates.is_empty(), "{at}");
                    }
                    _ => assert!(q.fates.is_empty() && q.missing.is_empty(), "{at}"),
                }
            }
        }
    }
    // The cases name refusals both ways: a candidate refused, and a body
    // atom missing.
    assert_eq!(reasons, BTreeSet::from(["missing", "refused"]));
}

#[test]
fn the_cases_cover_foundation_5_4() {
    // A case covers an id when its name is the id or begins with the id and
    // "-", as for the contract's vector cases.
    for (name, letter, last) in [
        ("place", "P", 9),
        ("evidence", "V", 9),
        ("standing", "W", 8),
        ("recall", "L", 8),
        ("links", "N", 7),
    ] {
        let names: Vec<String> = cases(name).into_iter().map(|c| c.name).collect();
        for n in 1..=last {
            let id = format!("{letter}{n}");
            assert!(
                names
                    .iter()
                    .any(|c| *c == id || c.starts_with(&format!("{id}-"))),
                "{name}: no case covers {id}"
            );
        }
        for c in &names {
            assert!(c.starts_with(letter), "{name}: {c}");
        }
    }
}

#[test]
fn removing_any_part_changes_some_case() {
    let mut removed = 0;
    for name in SETS {
        let rs = load(name);
        let all = if name == "decay" {
            Vec::new()
        } else {
            cases(name)
        };
        let c = compile(rs.clone()).unwrap();
        let base: Vec<Value> = all.iter().map(|k| decided(&c, k)).collect();
        for part in rs.parts() {
            removed += 1;
            let less = rs.without(&part);
            let changed = match compile(less) {
                Err(lints) => !lints.is_empty(),
                Ok(less) => all.iter().zip(&base).any(|(k, b)| decided(&less, k) != *b),
            };
            assert!(changed, "{name}: removing {part} changes no case");
        }
    }
    // Rules, overturn conditions, conflicts and outranking pairs of the five
    // sets with rules; the decay windows have none.
    assert!(load("decay").parts().is_empty());
    assert!(removed >= 60, "{removed}");
}

/// The lists whose order carries no meaning, each permuted alone with the
/// others as written.
#[derive(Clone, Copy, Debug, PartialEq)]
enum List {
    Rules,
    Overturns,
    Conflicts,
    Outranks,
}

fn each_order_of(list: List) {
    let mut lists = 0;
    for name in WITH_CASES {
        let rs = load(name);
        let spec = Spec::of(&rs, rs.limits());
        let n = match list {
            List::Rules => spec.rules.len(),
            List::Overturns => spec.overturns.len(),
            List::Conflicts => spec.conflicts.len(),
            List::Outranks => spec.outranks.len(),
        };
        if n < 2 {
            continue;
        }
        lists += 1;
        let all = cases(name);
        let c = compile(rs.clone()).unwrap();
        let base: Vec<Value> = all.iter().map(|k| outcome(&c, k)).collect();
        for order in orders(n, &format!("{name}-{list:?}")) {
            let mut s = spec.clone();
            match list {
                List::Rules => s.rules = permuted(&s.rules, &order),
                List::Overturns => s.overturns = permuted(&s.overturns, &order),
                List::Conflicts => s.conflicts = permuted(&s.conflicts, &order),
                List::Outranks => s.outranks = permuted(&s.outranks, &order),
            }
            let again = parse_toml(&render(&s)).unwrap();
            assert_eq!(hash(&again), hash(&rs), "{name} with {list:?} as {order:?}");
            let c = compile(again).unwrap();
            for (case, want) in all.iter().zip(&base) {
                assert_eq!(
                    outcome(&c, case),
                    *want,
                    "{name} {} with {list:?} as {order:?}",
                    case.name
                );
            }
        }
    }
    assert!(lists > 0, "{list:?}: no set has two or more");
}

#[test]
fn every_order_of_the_rules() {
    each_order_of(List::Rules);
}

#[test]
fn every_order_of_the_overturn_conditions() {
    each_order_of(List::Overturns);
}

#[test]
fn every_order_of_the_conflicts() {
    each_order_of(List::Conflicts);
}

#[test]
fn every_order_of_the_outranking_pairs() {
    each_order_of(List::Outranks);
}

#[test]
fn every_order_of_the_facts() {
    let mut lists = 0;
    for name in WITH_CASES {
        let c = compiled(name);
        for case in cases(name) {
            if case.facts.len() < 2 {
                continue;
            }
            lists += 1;
            let want = outcome(&c, &case);
            for order in orders(case.facts.len(), &format!("{name}-{}-facts", case.name)) {
                let mut again = case.clone();
                again.facts = permuted(&case.facts, &order);
                assert_eq!(outcome(&c, &again), want, "{} as {order:?}", case.name);
            }
        }
    }
    assert!(lists > 20, "{lists}");
}

#[test]
fn every_list_shuffled_at_once() {
    // Seeded orders of every list at once: enums and their values,
    // parameters and enum-list values, predicates, rules and their bodies,
    // overturn conditions with their targets and bodies, conflicts,
    // outranking pairs and each case's facts.
    for name in SETS {
        let rs = load(name);
        let spec = Spec::of(&rs, rs.limits());
        let mut all = if name == "decay" {
            Vec::new()
        } else {
            cases(name)
        };
        let c = compile(rs.clone()).unwrap();
        let base: Vec<Value> = all.iter().map(|k| outcome(&c, k)).collect();
        let mut stream = Stream::new(&format!("{name}-all"));
        for _ in 0..AT_ONCE {
            let mut s = spec.clone();
            let mut none = Vec::new();
            shuffle_every_list(&mut stream, &mut s, &mut none);
            for case in &mut all {
                stream.shuffle(&mut case.facts);
            }
            let again = parse_toml(&render(&s)).unwrap();
            assert_eq!(hash(&again), hash(&rs), "{name} shuffled");
            let c = compile(again).unwrap();
            for (case, want) in all.iter().zip(&base) {
                assert_eq!(outcome(&c, case), *want, "{name} {} shuffled", case.name);
            }
        }
    }
}

/// An enum-list parameter of `enum_name` holding `values`.
fn list(enum_name: &str, values: &[&str]) -> Param {
    Param::EnumList {
        enum_name: enum_name.to_string(),
        values: values.iter().map(|v| v.to_string()).collect(),
    }
}

#[test]
fn the_evidence_and_place_parameters_are_the_design_s() {
    // The quote rule: at least 12 words, in fewer than 3 other records of
    // the read scope; repeats count once per record per day; and the tool
    // kinds that bring outside content (design 5; contract, reading 46).
    let want = BTreeMap::from([
        ("day_secs".to_string(), Param::Integer(86_400)),
        ("max_other".to_string(), Param::Integer(3)),
        ("min_words".to_string(), Param::Integer(12)),
        (
            "taint_sources".to_string(),
            list("tool", &["outside-tool", "web-fetch", "web-search"]),
        ),
    ]);
    assert_eq!(load("evidence").params(), &want);
    // The type list: text gives Text, images Images, audio Sound, and a
    // tool use and its result Actions; no part gives Motion or
    // Measurements (design 3; contract, reading 41).
    let want = BTreeMap::from([
        (
            "actions_parts".to_string(),
            list("part", &["tool-result", "tool-use"]),
        ),
        ("images_parts".to_string(), list("part", &["image/*"])),
        ("sound_parts".to_string(), list("part", &["audio/*"])),
        ("text_parts".to_string(), list("part", &["text"])),
    ]);
    assert_eq!(load("place").params(), &want);
    for name in ["links", "recall", "standing"] {
        assert!(load(name).params().is_empty(), "{name}");
    }
}

#[test]
fn the_decay_windows_are_design_5_s() {
    // Thin rolls off at age 1, Disputed expires at age 2, an Established
    // record ticks every 7 periods and fades at 3 ticks, and a period is
    // 345,600 seconds (design 5, "Change over time"; foundation 5.3,
    // T9-T11). The set holds no rule, so no fact is given and no run holds
    // anything.
    let rs = load("decay");
    let want = BTreeMap::from([
        ("disputed_expiry".to_string(), Param::Integer(2)),
        ("fade_every".to_string(), Param::Integer(7)),
        ("fade_out".to_string(), Param::Integer(3)),
        ("period_secs".to_string(), Param::Integer(345_600)),
        ("thin_rolloff".to_string(), Param::Integer(1)),
    ]);
    assert_eq!(rs.params(), &want);
    assert!(rs.rules().is_empty() && rs.predicates().is_empty());
    let c = compile(rs).unwrap();
    let r = run(&c.facts()).unwrap();
    assert!(r.held().is_empty() && r.undecided().is_empty());
}
