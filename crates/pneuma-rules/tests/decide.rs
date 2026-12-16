//! Foundation steps F3.3a to F3.3f against `spikes/vectors/decide/`
//! (`docs/contracts/decide.md`, sections 1 and 3 to 8), through
//! `pneuma-rules` until `pneuma-decide` (F3.4) brings the builders and the
//! decision to Rust:
//!
//! - D1: the place, evidence, standing, recall and links sets under
//!   `rules/` have the id and hash every decision names, and each case's facts give the
//!   run, its trace included, and the why-not answers the reference engine
//!   gave, under the set as shipped and with its limits raised by one, so
//!   that a run test compares only what the set decides.
//! - D2: P10, V10, W9, L9 and N8, each part of a set: the lints of its plain
//!   removal, and the cases its removal changes, judged on its repair when
//!   the checker refuses it (reason.md, reading 62).
//! - D5: each record's place and "also" entries in a place decision are the
//!   `place` and `also` atoms the run holds, one each, and each claim's
//!   state, with the ids that decided it, is its candidate's fate in the
//!   run's trace (section 3.4).
//! - D8: each use's and copy's outcome in an evidence decision is its
//!   candidate's fate in the run's trace (section 4.4), and the items are
//!   those the held atoms give (section 4.3).
//! - D9: the taint events of V3-tool-kinds and V12 are the tool uses whose
//!   kind the set's `taint_sources` lists, and each V12 list, written into
//!   the set's text, gives the hash its case names.
//! - D12: each supersession's and contradiction's state in a standing
//!   decision is its candidate's fate in the run's trace (section 5.4), and
//!   each record's standing is the held atoms and the batch's cap (section
//!   5.3).
//! - D15: each record's result in a recall decision is its `eligible`
//!   candidate's fate in the run's trace and the held `hit` atoms (section
//!   6.4), and the abstain reason and the reasons that applied are the held
//!   `abstain` atom and the abstain candidates' fates (section 6.3).
//! - D16: L11, each abstain order written into the recall set's text as its
//!   outranking pairs, gives the hash its case names, and over L8-all-five's
//!   facts the abstain reason and reasons it names.
//! - D19: each pair's state in a links decision, with the ids that decided
//!   it, is the held `confirmed` or `retired` atom and its confirming
//!   candidates' fates in the run's trace (section 7.4), and the pairs
//!   decided are the `proposed` facts, each written lower id first.
//! - D22: U1, the six sets under `rules/` and nothing else, each with the id,
//!   hash, parts, stages and parameters its entry names; every part of
//!   every set listed in its removal case, each changing some named case of
//!   its file; the decay set parameters only; 74 parts in all.
//! - D23: U2, each decay window the recall builder reads moved by one each
//!   way, written into the decay set's text, gives the hash its case names,
//!   and each recall case it names changes only `state` facts and so runs
//!   otherwise, its trace included.
//! - P11, V11, W10, L10 and N9: every refusal code is a code of the
//!   contract's Code table, and each code of the table is some place case's;
//!   the evidence builder's are its Evidence code table's, the standing
//!   builder's its Standing code table's, the recall builder's its Recall
//!   code table's, and the links builder's its Links code table's.

// Reads the shipped sets, their vectors and their contract from disk, which
// the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use common::{render, repaired, Spec};
use pneuma_rules::{
    check, compile, parse_toml, run, Atom, Compiled, Fate, Lint, Outranks, Param, RuleSet, Run,
};
use serde_json::{json, Value};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn set(name: &str) -> RuleSet {
    let text = std::fs::read_to_string(repo().join(format!("rules/{name}.toml"))).unwrap();
    parse_toml(&text).unwrap_or_else(|e| panic!("rules/{name}.toml: refused with {e}"))
}

fn vectors(name: &str) -> Vec<Value> {
    let path = repo().join(format!("spikes/vectors/decide/{name}.json"));
    let doc: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(doc["contract"], "decide");
    doc["cases"].as_array().unwrap().clone()
}

/// The cases the builders gave facts: every case but the removals, the
/// refusals, V12 and L11.
fn decision_cases(name: &str) -> Vec<Value> {
    vectors(name)
        .into_iter()
        .filter(|c| c["expect"].get("facts").is_some())
        .collect()
}

fn case_named(set_name: &str, case: &str) -> Value {
    vectors(set_name)
        .into_iter()
        .find(|k| name(k) == case)
        .unwrap_or_else(|| panic!("{case}"))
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

fn atom_of(parts: &[&str]) -> Atom {
    Atom::new(parts.iter().map(|p| p.to_string()))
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

/// D1 for one set: each case's facts give the run, trace included, and the
/// why-not answers its vector holds. It compares only what the rules
/// decide, so a change to a set's text that decides nothing otherwise,
/// such as a limit raised, passes it, and a hand mutant that names it is
/// killed by a case's run. Returns the cases' names.
fn runs_as_its_vectors_say(set_name: &str) -> Vec<String> {
    runs_as_vectors_say(&compile(set(set_name)).unwrap(), set_name)
}

/// The run and why-not answers of each case of `set_name`'s file, under `c`.
fn runs_as_vectors_say(c: &Compiled, set_name: &str) -> Vec<String> {
    let all = decision_cases(set_name);
    for case in &all {
        let at = name(case);
        let expect = &case["expect"];
        let r = run_of(c, case);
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
    all.iter().map(|k| name(k).to_string()).collect()
}

/// D1: every decision of the five sets with rules names its set's id and
/// hash, so that an event can be reproduced from the rule version.
#[test]
fn each_decision_names_its_sets_id_and_hash() {
    for set_name in ["place", "evidence", "standing", "recall", "links"] {
        let c = compile(set(set_name)).unwrap();
        let all = decision_cases(set_name);
        assert!(!all.is_empty(), "{set_name}");
        for case in &all {
            assert_eq!(
                case["expect"]["decision"]["set"],
                json!({"id": c.id(), "hash": c.hash()}),
                "{}",
                name(case)
            );
        }
    }
}

/// Each set's limits raised by one change its hash and nothing it decides:
/// every case still runs as its vector says, so the run tests compare only
/// what a set decides, and a hand mutant naming one is killed by a case's
/// run, never by the hash alone.
#[test]
fn a_limit_raised_leaves_every_case_running_as_its_vector_says() {
    for set_name in ["place", "evidence", "standing", "recall", "links"] {
        let rs = set(set_name);
        let l = rs.limits();
        let mut raised = l;
        raised.max_facts += 1;
        let more = parse_toml(&render(&Spec::of(&rs, raised))).unwrap();
        assert_eq!(more.limits().max_facts, l.max_facts + 1, "{set_name}");
        let c = compile(more).unwrap();
        assert_ne!(c.hash(), compile(rs).unwrap().hash(), "{set_name}");
        assert!(!runs_as_vectors_say(&c, set_name).is_empty(), "{set_name}");
    }
}

/// Whether some case covers each of `letter`1 to `letter``last`: its name is
/// the id or begins with the id and "-".
fn covers(names: &[String], letter: &str, last: u32) {
    for id in 1..=last {
        let id = format!("{letter}{id}");
        assert!(
            names
                .iter()
                .any(|n| *n == id || n.starts_with(&format!("{id}-"))),
            "no case covers {id}"
        );
    }
}

#[test]
fn each_place_case_runs_as_its_vector_says() {
    let names = runs_as_its_vectors_say("place");
    // Contract, "Cases": P1 to P9 and their variants, every case with a
    // batch the builders accept.
    assert_eq!(names.len(), 45);
    covers(&names, "P", 9);
}

#[test]
fn each_evidence_case_runs_as_its_vector_says() {
    let names = runs_as_its_vectors_say("evidence");
    // Contract, "Cases": V1 to V9 and their variants.
    assert_eq!(names.len(), 53);
    covers(&names, "V", 9);
}

#[test]
fn each_standing_case_runs_as_its_vector_says() {
    let names = runs_as_its_vectors_say("standing");
    // Contract, "Cases": W1 to W8 and their variants.
    assert_eq!(names.len(), 27);
    covers(&names, "W", 8);
}

#[test]
fn each_recall_case_runs_as_its_vector_says() {
    let names = runs_as_its_vectors_say("recall");
    // Contract, "Cases": L1 to L8, L12 and their variants.
    assert_eq!(names.len(), 51);
    covers(&names, "L", 8);
    assert!(names.iter().any(|n| n == "L12"), "{names:?}");
}

#[test]
fn each_links_case_runs_as_its_vector_says() {
    let names = runs_as_its_vectors_say("links");
    // Contract, "Cases": N1 to N7 and their variants.
    assert_eq!(names.len(), 42);
    covers(&names, "N", 7);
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
    let c = compile(set("place")).unwrap();
    let mut states = BTreeSet::new();
    for case in decision_cases("place") {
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
            let head = atom_of(&head);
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

/// A conclusion's outcome (contract, section 4.4): its candidate's fate,
/// or `not-verified` when the run formed none.
fn outcome_of(r: &Run, rule: &str, head: &Atom) -> Value {
    let found: Vec<_> = r
        .trace()
        .stages
        .iter()
        .flat_map(|s| &s.candidates)
        .filter(|k| k.rule == rule && k.head == *head)
        .collect();
    let state = match found.as_slice() {
        [] => return json!({"state": "not-verified", "by": []}),
        [one] => match one.fate {
            Fate::Held => "admitted",
            Fate::Outranked => "outranked",
            Fate::Overturned => "refused",
            fate => panic!("{rule} {head}: {fate}"),
        },
        _ => panic!("{rule} {head}: {} candidates", found.len()),
    };
    json!({"state": state, "by": found[0].by})
}

/// The items the held conclusions give each record (contract, section
/// 4.3), as (link, constraint, adaptation).
fn items_of(held: &BTreeSet<Atom>) -> BTreeMap<String, [u64; 3]> {
    let mut items: BTreeMap<String, [u64; 3]> = BTreeMap::new();
    for a in held {
        let parts = a.parts();
        let to = parts[1].clone();
        let quote = parts.get(3).is_some_and(|h| h == "quote");
        let gained = match a.predicate() {
            "citation" => [1, u64::from(quote), 0],
            "later_citation" => [1, 0, u64::from(quote)],
            "quote_constraint" | "witness" => [0, 1, 0],
            // Taint is a conclusion too, which the person's clearing can
            // overturn (contract, reading 89); it gives no item.
            "tainted" => continue,
            p => panic!("{p} gives no item"),
        };
        let entry = items.entry(to).or_default();
        for (n, g) in entry.iter_mut().zip(gained) {
            *n += g;
        }
    }
    items
}

#[test]
fn each_evidence_decision_is_read_from_the_run() {
    let c = compile(set("evidence")).unwrap();
    let mut outcomes = BTreeSet::new();
    for case in decision_cases("evidence") {
        let at = name(&case);
        let r = run_of(&c, &case);
        let decision = &case["expect"]["decision"];
        let batch = &case["input"]["batch"];
        // One entry per use of the batch, each with its conclusions'
        // outcomes.
        let uses = decision["uses"].as_array().unwrap();
        let want: BTreeSet<(&str, &str, &str)> = batch["uses"]
            .as_array()
            .unwrap()
            .iter()
            .map(|u| (text(&u["reply"]), text(&u["record"]), text(&u["how"])))
            .collect();
        let got: BTreeSet<(&str, &str, &str)> = uses
            .iter()
            .map(|u| (text(&u["reply"]), text(&u["record"]), text(&u["how"])))
            .collect();
        assert_eq!((got, uses.len()), (want.clone(), want.len()), "{at}: uses");
        for u in uses {
            let (x, y, how) = (text(&u["reply"]), text(&u["record"]), text(&u["how"]));
            let mut conclusions = vec![
                (
                    "citation",
                    format!("cite-by-{how}"),
                    atom_of(&["citation", x, y, how]),
                ),
                (
                    "later_citation",
                    format!("used-by-{how}"),
                    atom_of(&["later_citation", y, x, how]),
                ),
            ];
            if how == "quote" {
                conclusions.push((
                    "quote_constraint",
                    "quote-adds-constraint".to_string(),
                    atom_of(&["quote_constraint", y, x]),
                ));
            } else {
                assert!(u.get("quote_constraint").is_none(), "{at}: {x} {y}");
            }
            for (key, rule, head) in conclusions {
                let o = outcome_of(&r, &rule, &head);
                outcomes.insert(text(&o["state"]).to_string());
                assert_eq!(o, u[key], "{at}: {head}");
            }
        }
        // One entry per witness candidate the run formed, none left out.
        let copies = decision["copies"].as_array().unwrap();
        let formed: BTreeSet<Atom> = r
            .trace()
            .stages
            .iter()
            .flat_map(|s| &s.candidates)
            .filter(|k| k.rule == "copy-witnesses")
            .map(|k| k.head.clone())
            .collect();
        let named: BTreeSet<Atom> = copies
            .iter()
            .map(|w| atom_of(&["witness", text(&w["reply"]), text(&w["copy"])]))
            .collect();
        assert_eq!((named.len(), copies.len()), (formed.len(), formed.len()));
        assert_eq!(named, formed, "{at}: copies");
        for w in copies {
            let head = atom_of(&["witness", text(&w["reply"]), text(&w["copy"])]);
            let o = outcome_of(&r, "copy-witnesses", &head);
            outcomes.insert(text(&o["state"]).to_string());
            assert_eq!(o, w["witness"], "{at}: {head}");
        }
        // The items are those the held atoms give, one name per item:
        // links, then constraint items, then adaptation.
        let items: Vec<Value> = items_of(&r.held())
            .into_iter()
            .map(|(rec, counts)| {
                let gains: Vec<&str> = ["link", "constraint", "adaptation"]
                    .into_iter()
                    .zip(counts)
                    .flat_map(|(item, n)| std::iter::repeat_n(item, usize::try_from(n).unwrap()))
                    .collect();
                json!({"record": rec, "gains": gains})
            })
            .collect();
        assert_eq!(json!(items), decision["items"], "{at}: items");
    }
    // Every outcome of the contract's Outcome table is some case's.
    assert_eq!(
        outcomes,
        BTreeSet::from(["admitted", "not-verified", "outranked", "refused"].map(String::from))
    );
}

/// A supersession's or contradiction's state (contract, section 5.4): its
/// candidate's fate, or `not-established` when the run formed none.
fn standing_of(r: &Run, rule: &str, head: &Atom) -> (&'static str, Vec<String>) {
    let found: Vec<_> = r
        .trace()
        .stages
        .iter()
        .flat_map(|s| &s.candidates)
        .filter(|k| k.rule == rule && k.head == *head)
        .collect();
    match found.as_slice() {
        [] => ("not-established", Vec::new()),
        [one] => match one.fate {
            Fate::Held => ("stands", Vec::new()),
            Fate::Overturned => ("refused", one.by.clone()),
            fate => panic!("{rule} {head}: {fate}"),
        },
        _ => panic!("{rule} {head}: {} candidates", found.len()),
    }
}

fn seq(v: &Value) -> u64 {
    text(&v["seq"]).parse().unwrap()
}

#[test]
fn each_standing_decision_is_read_from_the_run() {
    let c = compile(set("standing")).unwrap();
    let mut states = BTreeSet::new();
    for case in decision_cases("standing") {
        let at = name(&case);
        let r = run_of(&c, &case);
        let held = r.held();
        let decision = &case["expect"]["decision"];
        let batch = &case["input"]["batch"];
        let records = batch["records"].as_array().unwrap();
        // Each supersession and contradiction, in log order, with the
        // state its candidate's fate gives.
        let mut made: Vec<&Value> = records
            .iter()
            .filter(|rec| rec["kind"] == "supersession")
            .collect();
        made.sort_by_key(|rec| seq(rec));
        let mut stands = 0;
        let mut want = Vec::new();
        for rec in made {
            let (s, t) = (text(&rec["id"]), text(&rec["target"]));
            let (state, by) = standing_of(
                &r,
                "supersession-stands",
                &atom_of(&["supersession_stands", s, t]),
            );
            states.insert(state);
            stands += usize::from(state == "stands");
            want.push(json!({"supersession": s, "target": t, "state": state, "by": by}));
        }
        assert_eq!(
            json!(want),
            decision["supersessions"],
            "{at}: supersessions"
        );
        let mut made: Vec<&Value> = batch["contradictions"].as_array().unwrap().iter().collect();
        made.sort_by_key(|k| seq(k));
        let mut want = Vec::new();
        for k in made {
            let (n, t) = (text(&k["note"]), text(&k["target"]));
            let (state, by) = standing_of(
                &r,
                "contradiction-stands",
                &atom_of(&["contradiction_stands", n, t]),
            );
            states.insert(state);
            stands += usize::from(state == "stands");
            want.push(
                json!({"contradiction": k["id"], "note": n, "target": t, "state": state, "by": by}),
            );
        }
        assert_eq!(
            json!(want),
            decision["contradictions"],
            "{at}: contradictions"
        );
        // Each record's standing, by id: the batch's cap and the held
        // marks.
        let mut ids: Vec<&str> = records.iter().map(|rec| text(&rec["id"])).collect();
        ids.sort_unstable();
        let mut marks = 0;
        let mut want = Vec::new();
        for id in ids {
            let rec = records.iter().find(|rec| text(&rec["id"]) == id).unwrap();
            let demoted = held.contains(&atom_of(&["demoted", id]));
            let disputed = held.contains(&atom_of(&["disputed", id]));
            marks += usize::from(demoted) + usize::from(disputed);
            let cap = rec.get("cap").cloned().unwrap_or(json!(false));
            want.push(json!({"record": id, "cap": cap, "demoted": demoted, "disputed": disputed}));
        }
        assert_eq!(json!(want), decision["records"], "{at}: records");
        // The run holds nothing the decision leaves out.
        assert_eq!(held.len(), stands + marks, "{at}: held {held:?}");
    }
    // Every state of the contract's Standing state table is some case's.
    assert_eq!(
        states,
        BTreeSet::from(["not-established", "refused", "stands"])
    );
}

/// The candidates of `rule` for `head` in the run's trace.
fn candidates<'r>(r: &'r Run, rule: &str, head: &Atom) -> Vec<&'r pneuma_rules::Candidate> {
    r.trace()
        .stages
        .iter()
        .flat_map(|s| &s.candidates)
        .filter(|k| k.rule == rule && k.head == *head)
        .collect()
}

/// A recall record's result (contract, section 6.4): its `eligible`
/// candidate's fate, and whether the run holds `hit(r)`; `out-of-scope`
/// when the run formed none.
fn result_of(r: &Run, id: &str) -> Value {
    let found = candidates(r, "eligible", &atom_of(&["eligible", id]));
    let (result, by) = match found.as_slice() {
        [] => ("out-of-scope", Vec::new()),
        [one] => match one.fate {
            Fate::Held if r.held().contains(&atom_of(&["hit", id])) => ("hit", Vec::new()),
            Fate::Held => ("eligible", Vec::new()),
            Fate::Overturned => ("skipped", one.by.clone()),
            fate => panic!("eligible {id}: {fate}"),
        },
        _ => panic!("eligible {id}: {} candidates", found.len()),
    };
    json!({"record": id, "result": result, "by": by})
}

/// The query's abstain reason and every reason that applied (contract,
/// section 6.3): the held `abstain` atom, or null; and each reason with a
/// candidate the run did not overturn, the held one first and the rest by
/// how many reasons outrank each, so the order is the set's alone.
fn abstain_of(r: &Run) -> (Value, Vec<String>) {
    let held: Vec<String> = r
        .held()
        .iter()
        .filter(|a| a.predicate() == "abstain")
        .map(|a| a.parts()[1].clone())
        .collect();
    let mut rank: BTreeMap<String, usize> = BTreeMap::new();
    for k in r.trace().stages.iter().flat_map(|s| &s.candidates) {
        if k.head.predicate() != "abstain" || !matches!(k.fate, Fate::Held | Fate::Outranked) {
            continue;
        }
        let reason = k.head.parts()[1].clone();
        let n = if matches!(k.fate, Fate::Held) {
            0
        } else {
            k.by.len()
        };
        // A reason's candidates share their head's fate.
        assert_eq!(*rank.entry(reason.clone()).or_insert(n), n, "{reason}");
    }
    let mut ranked: Vec<(usize, String)> = rank.into_iter().map(|(x, n)| (n, x)).collect();
    ranked.sort();
    let ranks: Vec<usize> = ranked.iter().map(|(n, _)| *n).collect();
    assert_eq!(ranks, (0..ranked.len()).collect::<Vec<_>>(), "{ranked:?}");
    let reasons: Vec<String> = ranked.into_iter().map(|(_, x)| x).collect();
    match held.as_slice() {
        [] => {
            assert!(reasons.is_empty(), "{reasons:?} applied, and none held");
            (Value::Null, reasons)
        }
        [one] => {
            assert_eq!(&reasons[0], one);
            (json!(one), reasons)
        }
        _ => panic!("{} abstain reasons held", held.len()),
    }
}

#[test]
fn each_recall_decision_is_read_from_the_run() {
    let c = compile(set("recall")).unwrap();
    let mut results = BTreeSet::new();
    let mut abstained = BTreeSet::new();
    for case in decision_cases("recall") {
        let at = name(&case);
        let r = run_of(&c, &case);
        let decision = &case["expect"]["decision"];
        let batch = &case["input"]["batch"];
        // Each record of the batch, by id, with its result.
        let mut ids: Vec<&str> = batch["records"]
            .as_array()
            .unwrap()
            .iter()
            .map(|rec| text(&rec["id"]))
            .collect();
        ids.sort_unstable();
        let records: Vec<Value> = ids.iter().map(|id| result_of(&r, id)).collect();
        assert_eq!(json!(records), decision["records"], "{at}: records");
        let (abstain, reasons) = abstain_of(&r);
        assert_eq!(abstain, decision["abstain"], "{at}: abstain");
        assert_eq!(json!(reasons), decision["reasons"], "{at}: reasons");
        // The run holds nothing the decision leaves out, and abstains only
        // when no hit survives.
        let count = |result: &str| records.iter().filter(|x| x["result"] == result).count();
        assert_eq!(abstain.is_null(), count("hit") > 0, "{at}");
        assert_eq!(
            r.held().len(),
            count("eligible") + 2 * count("hit") + usize::from(!abstain.is_null()),
            "{at}: held {:?}",
            r.held()
        );
        results.extend(records.iter().map(|x| text_of(&x["result"])));
        abstained.extend(abstain.as_str().map(String::from));
    }
    // Every result of the contract's Recall result table, and every abstain
    // reason, is some case's.
    assert_eq!(
        results,
        BTreeSet::from(["eligible", "hit", "out-of-scope", "skipped"].map(String::from))
    );
    assert_eq!(abstained.len(), 5, "{abstained:?}");
}

/// A pair's state in a links decision and the ids that decided it
/// (contract, section 7.4): `confirmed` or `retired` by the rules whose
/// candidates held when the run holds that atom; else `refused` by every
/// overturn condition that matched when every confirming candidate was
/// overturned; else `proposed`, no rule having formed a candidate.
fn link_state(r: &Run, pair: &[String]) -> Value {
    let of = |head: &str| -> Vec<&pneuma_rules::Candidate> {
        r.trace()
            .stages
            .iter()
            .flat_map(|s| &s.candidates)
            .filter(|k| k.head.predicate() == head && k.head.parts()[1..] == *pair)
            .collect()
    };
    for (head, state) in [("confirmed", "confirmed"), ("retired", "retired")] {
        let mut atom = vec![head.to_string()];
        atom.extend(pair.iter().cloned());
        if r.held().contains(&Atom::new(atom)) {
            let by: BTreeSet<&str> = of(head)
                .iter()
                .filter(|k| matches!(k.fate, Fate::Held))
                .map(|k| k.rule.as_str())
                .collect();
            return json!({"pair": pair, "state": state, "by": by});
        }
    }
    // A moved link in force is confirmed or retired, never anything else.
    assert!(of("retired").is_empty(), "retired{pair:?} left unheld");
    let tried = of("confirmed");
    assert!(
        tried.iter().all(|k| matches!(k.fate, Fate::Overturned)),
        "confirmed{pair:?} left unheld and not overturned"
    );
    if tried.is_empty() {
        return json!({"pair": pair, "state": "proposed", "by": []});
    }
    let by: BTreeSet<&str> = tried
        .iter()
        .flat_map(|k| k.by.iter().map(String::as_str))
        .collect();
    json!({"pair": pair, "state": "refused", "by": by})
}

#[test]
fn each_links_decision_is_read_from_the_run() {
    let c = compile(set("links")).unwrap();
    let mut states = BTreeSet::new();
    for case in decision_cases("links") {
        let at = name(&case);
        let r = run_of(&c, &case);
        let decision = &case["expect"]["decision"];
        // The pairs a run decides are its proposals: those plain code
        // proposed, and the moved links in force (section 7.3).
        let pairs: Vec<Vec<String>> = facts(&case)
            .iter()
            .filter(|a| a.predicate() == "proposed")
            .map(|a| a.parts()[1..].to_vec())
            .collect();
        for pair in &pairs {
            assert!(pair[0] < pair[1], "{at}: {pair:?} is not lower id first");
        }
        let links: Vec<Value> = pairs.iter().map(|p| link_state(&r, p)).collect();
        assert_eq!(json!(links), decision["links"], "{at}: links");
        // The run holds nothing the decision leaves out.
        let decided = links
            .iter()
            .filter(|x| x["state"] == "confirmed" || x["state"] == "retired")
            .count();
        assert_eq!(r.held().len(), decided, "{at}: held {:?}", r.held());
        states.extend(links.iter().map(|x| text_of(&x["state"])));
    }
    // Every state of the contract's Link state table is some case's.
    assert_eq!(
        states,
        BTreeSet::from(["confirmed", "proposed", "refused", "retired"].map(String::from))
    );
}

#[test]
fn each_abstain_order_is_the_sets_outranking_data() {
    let rs = set("recall");
    let shipped = compile(rs.clone()).unwrap().hash().to_string();
    let mut hashes = BTreeMap::new();
    for case in vectors("recall") {
        let Some(order) = case["input"].get("order") else {
            continue;
        };
        let at = name(&case);
        let order: Vec<String> = order.as_array().unwrap().iter().map(text_of).collect();
        let pairs: Vec<Outranks> = order
            .windows(2)
            .map(|w| Outranks {
                higher: format!("abstain-{}", w[0]),
                lower: format!("abstain-{}", w[1]),
            })
            .collect();
        if at == "L11-shipped" {
            // The shipped order is the set's own pairs, as written.
            let own: Vec<(String, String)> = Spec::of(&rs, rs.limits())
                .outranks
                .into_iter()
                .map(|p| (p.higher, p.lower))
                .collect();
            let want: Vec<(String, String)> = pairs
                .iter()
                .map(|p| (p.higher.clone(), p.lower.clone()))
                .collect();
            assert_eq!(own, want);
        }
        let mut s = Spec::of(&rs, rs.limits());
        s.outranks = pairs;
        let again = parse_toml(&render(&s)).unwrap_or_else(|e| panic!("{at}: {e}"));
        assert_eq!(check(&again), [], "{at}");
        let c = compile(again).unwrap();
        assert_eq!(c.hash(), text(&case["expect"]["hash"]), "{at}");
        // Over a case where every reason applies, the first reason of the
        // order holds and the reasons come in its order.
        let facts_of = case_named("recall", text(&case["input"]["case"]));
        let (abstain, reasons) = abstain_of(&run_of(&c, &facts_of));
        assert_eq!(abstain, case["expect"]["abstain"], "{at}");
        assert_eq!(json!(reasons), case["expect"]["reasons"], "{at}");
        assert_eq!(reasons, order, "{at}");
        hashes.insert(at.to_string(), c.hash().to_string());
    }
    assert_eq!(hashes.len(), 6);
    assert_eq!(hashes["L11-shipped"], shipped);
    let others: BTreeSet<&String> = hashes
        .iter()
        .filter(|(n, _)| *n != "L11-shipped")
        .map(|(_, h)| h)
        .collect();
    assert_eq!(others.len(), 5, "two orders give one hash");
    assert!(!others.contains(&shipped));
}

/// D2 for one set: the removal case's lints and changed cases, recomputed
/// for each of its `count` parts.
fn removals_change_the_cases_named(set_name: &str, removal: &str, count: usize) {
    let rs = set(set_name);
    let c = compile(rs.clone()).unwrap();
    let all: Vec<(String, Vec<Atom>)> = decision_cases(set_name)
        .iter()
        .map(|k| (name(k).to_string(), facts(k)))
        .collect();
    let base: Vec<Value> = all.iter().map(|(_, f)| decided(&c, f)).collect();
    let case = case_named(set_name, removal);
    let want = case["expect"]["parts"].as_array().unwrap();
    let parts = rs.parts();
    assert_eq!(parts.len(), count);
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

#[test]
fn removing_each_part_changes_the_cases_p10_names() {
    removals_change_the_cases_named("place", "P10", 17);
}

#[test]
fn removing_each_part_changes_the_cases_v10_names() {
    removals_change_the_cases_named("evidence", "V10", 19);
}

#[test]
fn removing_each_part_changes_the_cases_w9_names() {
    removals_change_the_cases_named("standing", "W9", 7);
}

#[test]
fn removing_each_part_changes_the_cases_l9_names() {
    removals_change_the_cases_named("recall", "L9", 20);
}

#[test]
fn removing_each_part_changes_the_cases_n8_names() {
    removals_change_the_cases_named("links", "N8", 11);
}

/// The codes in the first column of the contract's table whose header
/// starts with `header`, in order.
fn contract_codes(header: &str) -> Vec<String> {
    let text = std::fs::read_to_string(repo().join("docs/contracts/decide.md")).unwrap();
    let rows: Vec<Vec<&str>> = text
        .lines()
        .skip_while(|line| !line.starts_with(header))
        .take_while(|line| line.starts_with('|'))
        .map(|line| line.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert!(rows.len() > 2, "no table headed {header}");
    rows[2..]
        .iter()
        .map(|row| row[0].trim_matches('`').to_string())
        .collect()
}

/// Each refusal of a file gives codes of the table, every code of it some
/// case's; returns the number of refusals.
fn refusals_give_codes_of(set_name: &str, header: &str, prefix: &str) -> usize {
    let codes = contract_codes(header);
    let mut seen = BTreeSet::new();
    let mut refusals = 0;
    for case in vectors(set_name) {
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
        assert!(name(&case).starts_with(prefix), "{}", name(&case));
    }
    assert_eq!(seen.len(), codes.len(), "{seen:?}");
    refusals
}

#[test]
fn each_refusal_gives_codes_of_the_contract() {
    assert_eq!(refusals_give_codes_of("place", "| Code |", "P11-"), 22);
    assert_eq!(
        refusals_give_codes_of("evidence", "| Evidence code |", "V11-"),
        34
    );
    assert_eq!(
        refusals_give_codes_of("standing", "| Standing code |", "W10-"),
        35
    );
    assert_eq!(
        refusals_give_codes_of("recall", "| Recall code |", "L10-"),
        31
    );
    assert_eq!(refusals_give_codes_of("links", "| Links code |", "N9-"), 36);
    // The evidence, standing, recall and links builders' codes are the
    // place builder's, in its order.
    let all = contract_codes("| Code |");
    for header in [
        "| Evidence code |",
        "| Standing code |",
        "| Recall code |",
        "| Links code |",
    ] {
        let some = contract_codes(header);
        let in_order: Vec<&String> = all.iter().filter(|c| some.contains(c)).collect();
        assert_eq!(in_order, some.iter().collect::<Vec<_>>(), "{header}");
    }
}

/// The values of the set's `taint_sources`.
fn taint_sources(rs: &RuleSet) -> BTreeSet<String> {
    match &rs.params()["taint_sources"] {
        Param::EnumList { enum_name, values } => {
            assert_eq!(enum_name, "tool");
            values.clone()
        }
        p => panic!("taint_sources is {p:?}"),
    }
}

/// The taint events capture writes for the tool uses (contract, section
/// 4.2): one for each use whose kind is listed, in the uses' order.
fn taint_events(rs: &RuleSet, sources: &BTreeSet<String>, tools: &Value) -> Value {
    let kinds = &rs.enums()["tool"];
    let events: Vec<Value> = tools
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| {
            let kind = text(&t["kind"]);
            assert!(kinds.contains(kind), "{kind} is no tool kind");
            sources.contains(kind)
        })
        .map(|t| json!({"session": t["session"], "seq": t["seq"], "source": t["kind"]}))
        .collect();
    json!(events)
}

fn listed(v: &Value) -> BTreeSet<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| text(s).to_string())
        .collect()
}

#[test]
fn taint_events_are_the_tool_uses_of_the_listed_kinds() {
    let rs = set("evidence");
    let shipped = taint_sources(&rs);
    // V3-tool-kinds' batch holds the events the shipped list gives for one
    // use of each kind, so its replies are tainted by that list alone.
    let case = case_named("evidence", "V3-tool-kinds");
    let tools = &case["input"]["tools"];
    assert_eq!(
        listed(&json!(tools
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["kind"].clone())
            .collect::<Vec<_>>())),
        rs.enums()["tool"].clone()
    );
    assert_eq!(
        taint_events(&rs, &shipped, tools),
        case["input"]["batch"]["taints"]
    );
    // V12's events under each list.
    let mut events = 0;
    for case in vectors("evidence") {
        let Some(want) = case["expect"].get("taints") else {
            continue;
        };
        events += 1;
        let sources = listed(&case["input"]["taint_sources"]);
        assert_eq!(
            taint_events(&rs, &sources, &case["input"]["tools"]),
            *want,
            "{}",
            name(&case)
        );
        if name(&case) == "V12-events-shipped" {
            assert_eq!(sources, shipped);
        }
    }
    assert_eq!(events, 3);
}

#[test]
fn a_changed_taint_sources_list_changes_the_sets_hash() {
    let rs = set("evidence");
    let shipped = compile(rs.clone()).unwrap().hash().to_string();
    let mut hashes = BTreeMap::new();
    for case in vectors("evidence") {
        let Some(want) = case["expect"].get("hash") else {
            continue;
        };
        let mut s = Spec::of(&rs, rs.limits());
        let at = s
            .params
            .iter()
            .position(|(n, _, _)| n == "taint_sources")
            .unwrap();
        s.params[at].2 = case["input"]["taint_sources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| text(v).to_string())
            .collect();
        let toml = render(&s);
        let again = parse_toml(&toml).unwrap_or_else(|e| panic!("{}: {e}", name(&case)));
        let got = compile(again).unwrap().hash().to_string();
        assert_eq!(got, text_of(want), "{}", name(&case));
        hashes.insert(name(&case).to_string(), got);
    }
    assert_eq!(hashes.len(), 9);
    assert_eq!(hashes["V12-shipped"], shipped);
    assert_eq!(hashes["V12-reordered"], shipped);
    let others: BTreeSet<&String> = hashes
        .iter()
        .filter(|(n, _)| !["V12-shipped", "V12-reordered"].contains(&n.as_str()))
        .map(|(_, h)| h)
        .collect();
    assert_eq!(others.len(), 7, "two changed lists give one hash");
    assert!(!others.contains(&shipped));
}

fn text_of(v: &Value) -> String {
    text(v).to_string()
}

/// The integer in a decimal string member.
fn count(v: &Value) -> usize {
    text(v).parse().unwrap()
}

#[test]
fn the_six_sets_are_the_ones_u1_names() {
    let case = case_named("sets", "U1");
    let entries = case["expect"]["sets"].as_array().unwrap();
    let names: Vec<&str> = entries.iter().map(|e| text(&e["set"])).collect();
    assert_eq!(
        names,
        ["place", "evidence", "standing", "recall", "links", "decay"]
    );
    assert_eq!(case["input"]["sets"], json!(names));
    let mut on_disk: Vec<String> = std::fs::read_dir(repo().join("rules"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    on_disk.sort();
    let mut want: Vec<String> = names.iter().map(|n| format!("{n}.toml")).collect();
    want.sort();
    assert_eq!(on_disk, want, "rules/ holds the six sets and nothing else");
    let mut total = 0;
    for e in entries {
        let n = text(&e["set"]);
        let rs = set(n);
        assert!(check(&rs).is_empty(), "{n}: the checker refuses it");
        let c = compile(rs.clone()).unwrap();
        assert_eq!(rs.id(), format!("pneuma-rules-{n}/0"));
        assert_eq!(rs.id(), text(&e["id"]));
        assert_eq!(c.hash(), text(&e["hash"]), "{n}");
        assert_eq!(c.stages() as usize, count(&e["stages"]), "{n}");
        let params: Vec<&String> = rs.params().keys().collect();
        assert_eq!(json!(params), e["params"], "{n}");
        let parts = rs.parts();
        let ids: Vec<String> = parts.iter().map(|p| p.to_string()).collect();
        assert_eq!(json!(ids), e["parts"], "{n}");
        let of = |prefix: &str| ids.iter().filter(|p| p.starts_with(prefix)).count();
        assert_eq!(
            [
                of("rule:"),
                of("overturn:"),
                of("conflict:"),
                of("outranks:")
            ],
            [
                rs.rules().len(),
                rs.overturns().len(),
                rs.conflicts().len(),
                rs.outranks().len()
            ],
            "{n}"
        );
        total += parts.len();
        match e["removal"].as_str() {
            // Every part of the set, each changing some named case of its
            // own file; D2 recomputes which.
            Some(removal) => {
                let named: BTreeSet<String> = decision_cases(n)
                    .iter()
                    .map(|k| name(k).to_string())
                    .collect();
                let listed = case_named(n, removal)["expect"]["parts"].clone();
                let listed = listed.as_array().unwrap();
                let removed: Vec<String> = listed.iter().map(|p| text_of(&p["part"])).collect();
                assert_eq!(removed, ids, "{removal} lists every part of {n}");
                for p in listed {
                    let changes = p["changes"].as_array().unwrap();
                    assert!(!changes.is_empty(), "{n}: {} changes no case", p["part"]);
                    for c in changes {
                        assert!(named.contains(text(c)), "{n}: {c} is no case");
                    }
                }
            }
            // The decay set: parameters only, so no part to remove and no
            // run that holds anything.
            None => {
                assert_eq!(n, "decay");
                assert!(parts.is_empty() && rs.predicates().is_empty() && rs.enums().is_empty());
                let l = rs.limits();
                assert_eq!((l.max_facts, l.max_candidates, l.max_held), (0, 0, 0));
            }
        }
    }
    assert_eq!(total, 74);
    assert_eq!(count(&case["expect"]["parts"]), total);
}

/// The decay set with one integer parameter set to `value`, as text the
/// crate loads.
fn decay_with(param: &str, value: i64) -> RuleSet {
    let rs = set("decay");
    let mut s = Spec::of(&rs, rs.limits());
    let at = s.params.iter().position(|(n, _, _)| n == param).unwrap();
    s.params[at].1 = Param::Integer(value);
    parse_toml(&render(&s)).unwrap_or_else(|e| panic!("{param} = {value}: {e}"))
}

#[test]
fn each_decay_window_moved_by_one_changes_the_recall_cases_u2_names() {
    let decay = set("decay");
    let shipped = compile(decay.clone()).unwrap().hash().to_string();
    let recall = compile(set("recall")).unwrap();
    let mut hashes = BTreeSet::new();
    let mut moved = BTreeSet::new();
    for case in vectors("sets") {
        if !name(&case).starts_with("U2-") {
            continue;
        }
        let n = name(&case).to_string();
        let param = text(&case["input"]["param"]);
        let value: i64 = text(&case["input"]["value"]).parse().unwrap();
        let Some(Param::Integer(was)) = decay.params().get(param) else {
            panic!("{n}: {param} is no integer of the decay set");
        };
        assert_eq!((value - was).abs(), 1, "{n}: a move by one");
        assert_eq!(n, format!("U2-{}-{value}", param.replace('_', "-")));
        let rs = decay_with(param, value);
        assert!(check(&rs).is_empty(), "{n}");
        let h = compile(rs).unwrap().hash().to_string();
        assert_eq!(h, text(&case["expect"]["hash"]), "{n}");
        hashes.insert(h);
        moved.insert(param.to_string());
        let changes = case["expect"]["changes"].as_array().unwrap();
        assert!(!changes.is_empty(), "{n} changes no case");
        for change in changes {
            let k = case_named("recall", text(&change["case"]));
            let before = facts(&k);
            let removed: Vec<Atom> = change["removed"]
                .as_array()
                .unwrap()
                .iter()
                .map(atom)
                .collect();
            let added: Vec<Atom> = change["added"]
                .as_array()
                .unwrap()
                .iter()
                .map(atom)
                .collect();
            assert!(!(removed.is_empty() && added.is_empty()), "{n}");
            for a in removed.iter().chain(&added) {
                assert_eq!(a.predicate(), "state", "{n}: only a record's state moves");
            }
            assert!(removed.iter().all(|a| before.contains(a)), "{n}");
            assert!(added.iter().all(|a| !before.contains(a)), "{n}");
            let after: Vec<Atom> = before
                .iter()
                .filter(|a| !removed.contains(a))
                .chain(&added)
                .cloned()
                .collect();
            let mut f = recall.facts();
            for a in after {
                f.insert(a).unwrap();
            }
            let r = run(&f).unwrap_or_else(|e| panic!("{n}: {e}"));
            assert_ne!(
                json!(r),
                k["expect"]["run"],
                "{n}: {} runs as before",
                change["case"]
            );
        }
    }
    // Each window the recall builder reads, each way; fade_every and
    // period_secs reach no recall case (section 8.3), and the grades claims
    // and their hand mutants hold them.
    assert_eq!(hashes.len(), 6);
    assert!(!hashes.contains(&shipped));
    assert_eq!(
        moved,
        BTreeSet::from(["disputed_expiry", "fade_out", "thin_rolloff"].map(String::from))
    );
}
