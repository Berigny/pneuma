//! Foundation step F1.5: the six rule sets under `rules/`, drafted there
//! and final since F3.3a to F3.3f (`docs/contracts/reason.md`, section 9;
//! `docs/contracts/decide.md`, section 8).
//!
//! - Each set loads, passes the checker and carries the id
//!   `pneuma-rules-<name>/0`.
//! - Each case of foundation 5.4 holds exactly the atoms it lists and leaves
//!   nothing undecided, and each why-not query gets its answer, from F3.3a's
//!   to F3.3e's vectors, `spikes/vectors/decide/place.json`,
//!   `evidence.json`, `standing.json`, `recall.json` and `links.json`
//!   (`docs/contracts/decide.md`, readings 1, 13, 35, 39 and 52).
//! - Each predicate's origin, model-writable and counted flags are of its
//!   design 9 class, and each rule's kind is the one the design names.
//! - Removing any one rule, overturn condition, conflict or outranking pair
//!   changes the held atoms, undecided records or error of some case, a
//!   removal the checker refuses being run on its repair (contract 7.1,
//!   X12, and reading 62); a rule or an outranking pair that decides
//!   nothing is found so.
//! - No order of any list changes a set's hash or any case's run, trace
//!   and why-not answers included: each list alone in every order or in
//!   seeded orders (contract, reading 32), and every list at once.
//! - The decay windows, the evidence set's quote rule, taint sources and
//!   normalisations, and the place set's type list are the design's, and
//!   each set's limits are the contract's drafts.
//! - Each place in force names the claim whose address it is, and each
//!   placed record one act whose "also" entries are in force; each claim
//!   and act names one record.
//! - D24: the hand list, `tools/hand_mutants.toml`, gives each set each
//!   change of foundation 2.5 that its text allows: a default rule made
//!   fixed, an outranking pair reversed, a conflict key widened and each
//!   parameter changed (`docs/contracts/decide.md`, section 8.4).

// Reads the shipped sets and their cases from disk, which the library never
// does.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use common::{orders, permuted, render, repaired, shuffle_every_list, Spec, Stream, AT_ONCE};
use pneuma_rules::{
    check, compile, hash, parse_toml, run, Atom, Compiled, Conflict, ConflictForm, Kind, Limits,
    Lint, Origin, Outranks, Param, PartId, Predicate, Rule, RuleKind, RuleSet, WhyNot, ENGINE_ID,
};
use serde_json::{json, Value};

/// The sets F1.5 drafts, by file name.
const SETS: [&str; 6] = ["decay", "evidence", "links", "place", "recall", "standing"];

/// The sets with cases: every set but the decay windows, which hold
/// parameters only.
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

/// One case: the facts, every atom the run must hold, and the why-not
/// queries.
#[derive(Clone)]
struct Case {
    name: String,
    facts: Vec<Atom>,
    held: BTreeSet<Atom>,
    why_not: Vec<Query>,
}

/// A set's cases, from its vectors: the place, evidence, standing, recall
/// and links sets' (`docs/contracts/decide.md`, readings 1, 13, 35, 39 and
/// 52).
fn cases(name: &str) -> Vec<Case> {
    vector_cases(name)
}

fn atom_of(v: &Value) -> Atom {
    Atom::new(
        v.as_array()
            .expect("an atom")
            .iter()
            .map(|a| a.as_str().expect("a string").to_string()),
    )
}

fn atoms_of(v: &Value) -> Vec<Atom> {
    v.as_array().expect("atoms").iter().map(atom_of).collect()
}

/// A set's cases from `spikes/vectors/decide/<name>.json`
/// (`docs/contracts/decide.md`): each case the builders gave facts, with
/// every atom its run holds and its why-not queries and answers. Removal
/// and refusal cases give no facts and are left out.
fn vector_cases(name: &str) -> Vec<Case> {
    let path = repo()
        .join("spikes/vectors/decide")
        .join(format!("{name}.json"));
    let doc: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(doc["contract"], "decide", "{name}");
    doc["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["expect"].get("facts").is_some())
        .map(|c| {
            let case_name = c["name"].as_str().unwrap().to_string();
            let expect = &c["expect"];
            let queries = c["input"]
                .get("why_not")
                .map(|q| q.as_array().unwrap().clone())
                .unwrap_or_default();
            let answers = expect
                .get("why_not")
                .map(|a| a.as_array().unwrap().clone())
                .unwrap_or_default();
            assert_eq!(queries.len(), answers.len(), "{case_name}");
            let why_not = queries
                .iter()
                .zip(&answers)
                .map(|(q, a)| {
                    let fates = a
                        .get("candidates")
                        .map(|cs| {
                            cs.as_array()
                                .unwrap()
                                .iter()
                                .map(|k| {
                                    let by =
                                        ["overturned_by", "outranked_by", "blocked_by", "against"]
                                            .iter()
                                            .find_map(|key| k.get(*key))
                                            .map(|ids| {
                                                ids.as_array()
                                                    .unwrap()
                                                    .iter()
                                                    .map(|i| i.as_str().unwrap().to_string())
                                                    .collect::<Vec<_>>()
                                            })
                                            .unwrap_or_default();
                                    std::iter::once(k["fate"].as_str().unwrap().to_string())
                                        .chain(by)
                                        .collect()
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    Query {
                        rule: q["rule"].as_str().unwrap().to_string(),
                        head: atom_of(&q["head"]),
                        reason: a["reason"].as_str().unwrap().to_string(),
                        fates,
                        missing: a.get("missing").map(atoms_of).unwrap_or_default(),
                    }
                })
                .collect();
            Case {
                facts: atoms_of(&expect["facts"]),
                held: atoms_of(&expect["run"]["held"]).into_iter().collect(),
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

/// Each shipped set's hash under `pneuma-reason/0` (contract, reading 71),
/// the evidence set's since its clearing (decide contract, reading 89);
/// `pneuma-decide`'s `SHIPPED` pins the same.
const HASHES: [(&str, &str); 6] = [
    (
        "decay",
        "sha256:4921dd5f85f175c33f0d04f81edf7c9b1f92a0d861de7ccdcc01d3f38de6a958",
    ),
    (
        "evidence",
        "sha256:51dc6e74f129b195088afdeeda8315c058b78b7b677586b1c252e19fd33f765f",
    ),
    (
        "links",
        "sha256:f1c40ef9689221c2ab603a52316c4b69f7ed8404683719d6f380de6ed13717cf",
    ),
    (
        "place",
        "sha256:b107b6eb3bf06cbc427674033f9a68e689cc80e795fb24c40ca9f40f2e6a4aaa",
    ),
    (
        "recall",
        "sha256:2a7ea304cfabf1d82f25df1130b83f05b7d6bdb30d6cae6f7e6b365792d9d6bf",
    ),
    (
        "standing",
        "sha256:29d9c42b28546c3e1661afb5aabcaa53b2c991485b3cc08219fdf1f8295c5f66",
    ),
];

#[test]
fn each_shipped_set_keeps_its_engine_id_and_hash() {
    // E34-T10: the status built-ins come under a new engine, and every
    // shipped set stays on pneuma-reason/0 with the id and hash it had.
    assert_eq!(HASHES.map(|(name, _)| name), SETS);
    for (name, want) in HASHES {
        let rs = load(name);
        assert_eq!(rs.engine(), "pneuma-reason/0", "{name}");
        assert_eq!(rs.engine_kind(), pneuma_rules::Engine::Reason0, "{name}");
        assert_eq!(rs.id(), format!("pneuma-rules-{name}/0"));
        assert_eq!(hash(&rs), want, "{name}");
    }
}

#[test]
fn each_case_holds_what_the_design_says() {
    let mut reasons = BTreeSet::new();
    let (mut count, mut queries) = (0, 0);
    for name in WITH_CASES {
        let c = compiled(name);
        let all = cases(name);
        count += all.len();
        queries += all.iter().map(|k| k.why_not.len()).sum::<usize>();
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
    // Contract 9.2's counts, so that a case dropped is a case missed.
    assert_eq!((count, queries), (212, 176));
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

/// The parts of a set whose removal changes no case's held atoms,
/// undecided records or error, a refused removal being judged by its
/// repair.
fn idle_parts(rs: &RuleSet, all: &[Case]) -> Vec<String> {
    let c = compile(rs.clone()).unwrap();
    let base: Vec<Value> = all.iter().map(|k| decided(&c, k)).collect();
    rs.parts()
        .into_iter()
        .filter(|part| {
            let less = repaired(rs, part);
            all.iter().zip(&base).all(|(k, b)| decided(&less, k) == *b)
        })
        .map(|part| part.to_string())
        .collect()
}

#[test]
fn removing_any_part_changes_some_case() {
    // Design 9: every rule and overturn condition must change some outcome,
    // shown by tests that remove each one. A removal the checker refuses
    // changes the lints (contract 7.1, X12), but a refusal is not an
    // outcome, so the cases run on its repair (reading 62).
    let mut removed = 0;
    let mut refused = 0;
    for name in WITH_CASES {
        let rs = load(name);
        assert_eq!(
            idle_parts(&rs, &cases(name)),
            Vec::<String>::new(),
            "{name}"
        );
        for part in rs.parts() {
            removed += 1;
            if !check(&rs.without(&part)).is_empty() {
                refused += 1;
            }
        }
    }
    // Rules, overturn conditions, conflicts and outranking pairs of the five
    // sets with rules; the decay windows have none.
    assert!(load("decay").parts().is_empty());
    assert_eq!(removed, 73);
    assert!(refused > 0 && refused < removed, "{refused}");
}

#[test]
fn a_rule_that_decides_nothing_fails_removal() {
    // Two rules that pass the checker and decide nothing in any case, each
    // placed inside an outranking chain, so that removing it alone leaves
    // the chain's ends unranked and the checker refuses the removal. Each
    // is found idle.
    let rs = load("place");
    let mut s = Spec::of(&rs, rs.limits());
    let dead = Atom::new(["place", "?r", "?a", "model", "?c"].map(String::from));
    // A claim that is both the person's and a model's: plain code writes
    // no such pair, so no case holds one.
    let body = vec![
        Atom::new(["model_claim", "?r", "?c", "?a"].map(String::from)),
        Atom::new(["person_claim", "?r", "?c", "?a"].map(String::from)),
    ];
    s.rules.push((
        Rule {
            id: "by-both".to_string(),
            kind: RuleKind::Default,
            head: dead,
            body: body.iter().cloned().collect(),
        },
        body,
    ));
    s.outranks.retain(|p| p.higher != "by-person");
    s.outranks.push(Outranks {
        higher: "by-person".to_string(),
        lower: "by-both".to_string(),
    });
    s.outranks.push(Outranks {
        higher: "by-both".to_string(),
        lower: "by-model".to_string(),
    });
    let with = parse_toml(&render(&s)).unwrap();
    assert_eq!(check(&with), []);
    assert_eq!(idle_parts(&with, &cases("place")), ["rule:by-both"]);

    let rs = load("recall");
    let mut s = Spec::of(&rs, rs.limits());
    let body = vec![
        Atom::new(["out_of_scope"].map(String::from)),
        Atom::new(["in_scope", "?r"].map(String::from)),
    ];
    s.rules.push((
        Rule {
            id: "abstain-dead".to_string(),
            kind: RuleKind::Default,
            head: Atom::new(["abstain", "no-match"].map(String::from)),
            body: body.iter().cloned().collect(),
        },
        body,
    ));
    for (o, targets, _) in &mut s.overturns {
        if o.id == "has-hit" {
            o.targets.insert("abstain-dead".to_string());
            targets.push("abstain-dead".to_string());
        }
    }
    s.outranks.retain(|p| p.higher != "abstain-none-verified");
    s.outranks.push(Outranks {
        higher: "abstain-none-verified".to_string(),
        lower: "abstain-dead".to_string(),
    });
    s.outranks.push(Outranks {
        higher: "abstain-dead".to_string(),
        lower: "abstain-no-match".to_string(),
    });
    let with = parse_toml(&render(&s)).unwrap();
    assert_eq!(check(&with), []);
    assert_eq!(idle_parts(&with, &cases("recall")), ["rule:abstain-dead"]);
}

#[test]
fn a_removal_that_leaves_a_conflict_on_a_given_predicate_is_judged() {
    // Removing the only rule that concludes a predicate makes it given by
    // the repair, and a conflict naming it then lies across stages. The
    // conflict blocks and outranks nothing once no rule concludes the
    // predicate, so the repair drops it and the cases still judge the
    // removal (reading 62).
    //
    // A conflict on the recall set's `eligible`, whose one position is its
    // key, can never see two heads differ: it decides nothing and is found
    // so, and removing the rule `eligible`, the one rule concluding the
    // predicate, which `hit` reads, is judged, not refused.
    let rs = load("recall");
    let mut s = Spec::of(&rs, rs.limits());
    s.conflicts.push(Conflict {
        id: "dead-conflict".to_string(),
        form: ConflictForm::Functional {
            predicate: "eligible".to_string(),
            key: vec![0],
        },
        may_be_undecided: false,
    });
    let with = parse_toml(&render(&s)).unwrap();
    assert_eq!(check(&with), []);
    assert!(!check(&with.without(&PartId::Rule("eligible".to_string()))).is_empty());
    assert_eq!(
        idle_parts(&with, &cases("recall")),
        ["conflict:dead-conflict"]
    );

    // A rule that reads `disputed` leaves the live conflict `superseded`
    // across stages once `mark-disputed` goes; every part still decides.
    let rs = load("standing");
    let mut s = Spec::of(&rs, rs.limits());
    s.predicates.push(Predicate {
        name: "shown_disputed".to_string(),
        args: vec![Kind::Record],
        origin: Origin::Derived,
        model_writable: false,
        counted: false,
    });
    let body = vec![Atom::new(["disputed", "?t"].map(String::from))];
    s.rules.push((
        Rule {
            id: "show-disputed".to_string(),
            kind: RuleKind::Default,
            head: Atom::new(["shown_disputed", "?t"].map(String::from)),
            body: body.iter().cloned().collect(),
        },
        body,
    ));
    let with = parse_toml(&render(&s)).unwrap();
    assert_eq!(check(&with), []);
    assert!(!check(&with.without(&PartId::Rule("mark-disputed".to_string()))).is_empty());
    assert_eq!(idle_parts(&with, &cases("standing")), Vec::<String>::new());
}

#[test]
fn an_outranking_pair_that_decides_nothing_fails_removal() {
    // A rule that no case fires, ranked last in the recall set's abstain
    // order by one outranking pair. Removing the pair leaves the rule
    // unranked under `abstain-first`, so the checker refuses the removal;
    // the repair lets that conflict stay undecided, the least change
    // (reading 62), and the other reasons keep their order, so no case
    // changes. The pair decides nothing and is found so. A repair that
    // dropped the conflict instead would let several abstain reasons hold
    // in the L8 cases, and judge the pair live.
    let rs = load("recall");
    let mut s = Spec::of(&rs, rs.limits());
    // Out of scope and an unknown place beside an erased record: the cases
    // that hold both reasons skip no record, so none meets this body.
    let body = vec![
        Atom::new(["out_of_scope"].map(String::from)),
        Atom::new(["unknown_place"].map(String::from)),
        Atom::new(["state", "?r", "erased"].map(String::from)),
    ];
    s.rules.push((
        Rule {
            id: "abstain-dead".to_string(),
            kind: RuleKind::Default,
            head: Atom::new(["abstain", "unknown-terms"].map(String::from)),
            body: body.iter().cloned().collect(),
        },
        body,
    ));
    s.outranks.push(Outranks {
        higher: "abstain-no-match".to_string(),
        lower: "abstain-dead".to_string(),
    });
    let with = parse_toml(&render(&s)).unwrap();
    assert_eq!(check(&with), []);
    let pair = PartId::Outranks {
        higher: "abstain-no-match".to_string(),
        lower: "abstain-dead".to_string(),
    };
    let refused: Vec<Lint> = check(&with.without(&pair)).iter().map(|f| f.lint).collect();
    assert_eq!(refused, [Lint::UnrankedConflict]);
    assert_eq!(
        idle_parts(&with, &cases("recall")),
        [
            "outranks:abstain-no-match>abstain-dead",
            "rule:abstain-dead"
        ]
    );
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

/// Each list `shuffle_every_list` orders, by a label that no order moves,
/// with its items as text: the set's lists, each list inside one of their
/// items, and the facts.
fn lists_of(s: &Spec, facts: &[Atom]) -> BTreeMap<String, Vec<String>> {
    fn texts<T: std::fmt::Debug>(items: impl IntoIterator<Item = T>) -> Vec<String> {
        items.into_iter().map(|x| format!("{x:?}")).collect()
    }
    let mut out = BTreeMap::new();
    out.insert("enums".to_string(), texts(s.enums.iter().map(|(n, _)| n)));
    for (n, values) in &s.enums {
        out.insert(format!("enum {n}"), texts(values));
    }
    out.insert(
        "params".to_string(),
        texts(s.params.iter().map(|(n, _, _)| n)),
    );
    for (n, _, values) in &s.params {
        out.insert(format!("param {n}"), texts(values));
    }
    out.insert(
        "predicates".to_string(),
        texts(s.predicates.iter().map(|p| &p.name)),
    );
    out.insert(
        "rules".to_string(),
        texts(s.rules.iter().map(|(r, _)| &r.id)),
    );
    for (r, body) in &s.rules {
        out.insert(format!("rule {}", r.id), texts(body));
    }
    out.insert(
        "overturns".to_string(),
        texts(s.overturns.iter().map(|(o, _, _)| &o.id)),
    );
    for (o, targets, body) in &s.overturns {
        out.insert(format!("overturn {} targets", o.id), texts(targets));
        out.insert(format!("overturn {} body", o.id), texts(body));
    }
    out.insert(
        "conflicts".to_string(),
        texts(s.conflicts.iter().map(|c| &c.id)),
    );
    out.insert("outranks".to_string(), texts(&s.outranks));
    out.insert("facts".to_string(), texts(facts));
    out
}

/// The at-once orders above are orders: over its `AT_ONCE` seeds,
/// `shuffle_every_list` keeps each list's items and moves each list of two
/// or more of some shipped set, or of a case's facts, out of its order.
#[test]
fn the_at_once_shuffle_moves_every_list_and_keeps_its_items() {
    let mut moved: BTreeMap<String, bool> = BTreeMap::new();
    for name in SETS {
        let rs = load(name);
        let mut spec = Spec::of(&rs, rs.limits());
        // No shipped overturn condition's body has two atoms, so each set's
        // first is given a second; the spec is only shuffled, never compiled.
        if let Some((_, _, body)) = spec.overturns.first_mut() {
            body.push(Atom::new(["shuffled", "?z"]));
        }
        let facts = if name == "decay" {
            Vec::new()
        } else {
            cases(name)
                .into_iter()
                .map(|c| c.facts)
                .max_by_key(Vec::len)
                .unwrap()
        };
        let before = lists_of(&spec, &facts);
        let mut stream = Stream::new(&format!("{name}-moved"));
        for _ in 0..AT_ONCE {
            let mut s = spec.clone();
            let mut f = facts.clone();
            shuffle_every_list(&mut stream, &mut s, &mut f);
            let after = lists_of(&s, &f);
            assert_eq!(
                after.keys().collect::<Vec<_>>(),
                before.keys().collect::<Vec<_>>(),
                "{name}"
            );
            for (label, items) in &before {
                let mut want = items.clone();
                let mut got = after[label].clone();
                want.sort();
                got.sort();
                assert_eq!(got, want, "{name} {label} keeps its items");
                if want.windows(2).any(|w| w[0] != w[1]) {
                    *moved.entry(format!("{name} {label}")).or_default() |= after[label] != *items;
                }
            }
        }
    }
    let kept: Vec<_> = moved.iter().filter(|(_, m)| !**m).map(|(l, _)| l).collect();
    assert!(kept.is_empty(), "never moved: {kept:?}");
    // Each kind of list has two or more items in some set, so none goes
    // unchecked.
    for kind in [
        " enums",
        " enum ",
        " params",
        " param ",
        " predicates",
        " rules",
        " rule ",
        " overturns",
        " targets",
        " body",
        " conflicts",
        " outranks",
        " facts",
    ] {
        assert!(
            moved.keys().any(|l| l.contains(kind)),
            "no list{kind} of two or more"
        );
    }
}

/// A set's predicates as (name, argument kinds, origin, model-writable,
/// counted).
type Row = (String, Vec<String>, &'static str, bool, bool);

fn table(name: &str) -> Vec<Row> {
    load(name)
        .predicates()
        .values()
        .map(|p| {
            (
                p.name.clone(),
                p.args.iter().map(ToString::to_string).collect(),
                p.origin.code(),
                p.model_writable,
                p.counted,
            )
        })
        .collect()
}

fn row(name: &str, args: &[&str], origin: &'static str, model: bool, counted: bool) -> Row {
    (
        name.to_string(),
        args.iter().map(|a| a.to_string()).collect(),
        origin,
        model,
        counted,
    )
}

#[test]
fn each_predicate_is_of_the_design_s_class() {
    // Design 9, "Inference proposes, determinism confirms": checked facts
    // come from plain code over the log (byte and hash matches, verify
    // results, counts, ages, taint and the person's acts); inferred facts
    // from models and the similarity half (a neighbour, a model's place
    // claim, the claims in a model-written record), which a model can
    // write. Counted are the conclusions no all-inferred rule may reach:
    // an evidence item, a confirmed link, a hit, eligibility, a band or an
    // opening. The checker's two guards rest on these flags and no run
    // reads them, so they are pinned here, by name in order.
    let (c, i, d) = ("checked", "inferred", "derived");
    let rec = "record";
    let want: [(&str, Vec<Row>); 5] = [
        (
            "evidence",
            vec![
                // The person's act, as of the reply's write.
                row("already_counted", &[rec, rec], c, false, false),
                // Evidence items.
                row("citation", &[rec, rec, "enum:how"], d, false, true),
                // A byte and hash match.
                row("copy_match", &[rec, rec], c, false, false),
                // A byte match of an id in the reply's text.
                row("id_match", &[rec, rec], c, false, false),
                row("later_citation", &[rec, rec, "enum:how"], d, false, true),
                // The log's author of the record.
                row("model_written", &[rec], c, false, false),
                // The log: the record has no capture.
                row("not_captured", &[rec], c, false, false),
                row("quote_constraint", &[rec, rec], d, false, true),
                row("quote_match", &[rec, rec], c, false, false),
                // The log's capture paths.
                row("repeat_path", &[rec, rec], c, false, false),
                row("same_path", &[rec, rec], c, false, false),
                // The log's taint events of the record's session.
                row("session_tainted", &[rec], c, false, false),
                // The person's act on the record's taint.
                row("taint_cleared", &[rec], c, false, false),
                // Taint: a session's taint, less the person's clearing.
                row("tainted", &[rec], d, false, false),
                // A byte match: a paste no capture matches.
                row("unmatched_paste", &[rec], c, false, false),
                // A verify result.
                row("verified", &[rec], c, false, false),
                row("witness", &[rec, rec], d, false, true),
            ],
        ),
        (
            "links",
            vec![
                // A confirmed link.
                row("confirmed", &[rec, rec], d, false, true),
                // The log's links and moves.
                row("in_force", &[rec, rec], c, false, false),
                // The person's act.
                row("joint_use", &[rec, rec], c, false, false),
                row("model_written", &[rec], c, false, false),
                row("moved", &[rec, rec], c, false, false),
                // In the first slice, by shared use only: the person's acts.
                row("proposed", &[rec, rec], c, false, false),
                row("retired", &[rec, rec], d, false, false),
                // Places in force, which the person's acts or the set decide.
                row("shared_kind", &[rec, rec], c, false, false),
                row("tainted", &[rec], c, false, false),
                // A verify result.
                row("verified_between", &[rec, rec, rec], c, false, false),
            ],
        ),
        (
            "place",
            vec![
                row("also", &[rec, rec, "source"], d, false, false),
                // The log: the type list's place for the record.
                row("closed", &[rec], c, false, false),
                row("default_place", &[rec, "address"], c, false, false),
                // The log's order of the person's acts that set "also"
                // entries, and of claims by one source.
                row("later_also", &[rec, rec], c, false, false),
                row("later_claim", &[rec, rec], c, false, false),
                // A model's place claim.
                row("model_claim", &[rec, rec, "address"], i, true, false),
                // The log's session of the claim.
                row("other_session", &[rec], c, false, false),
                // The person's acts.
                row("person_also", &[rec, rec], c, false, false),
                row("person_claim", &[rec, rec, "address"], c, false, false),
                row("place", &[rec, "address", "source", rec], d, false, false),
                row("replaced", &[rec], d, false, false),
                row("retracted", &[rec], c, false, false),
            ],
        ),
        (
            "recall",
            vec![
                row("abstain", &["enum:reason"], d, false, false),
                // Eligibility and a hit.
                row("eligible", &[rec], d, false, true),
                row("hit", &[rec], d, false, true),
                // Plain code's scope, place and match checks.
                row("in_scope", &[rec], c, false, false),
                row("matches", &[rec], c, false, false),
                row("out_of_scope", &[], c, false, false),
                // Counts and ages.
                row("state", &[rec, "enum:state"], c, false, false),
                row("unknown_place", &[], c, false, false),
                row("unknown_terms", &[], c, false, false),
                // A verify result.
                row("verified", &[rec], c, false, false),
            ],
        ),
        (
            "standing",
            vec![
                row("contradiction_stands", &[rec, rec], d, false, false),
                // The claims in a model-written record.
                row("contradicts", &[rec, rec], i, true, false),
                row("demoted", &[rec], d, false, false),
                row("disputed", &[rec], d, false, false),
                // Counts.
                row("maker_established", &[rec], c, false, false),
                // The person's act, on one supersession or contradiction.
                row("retracted", &[rec, rec], c, false, false),
                row("supersedes", &[rec, rec], i, true, false),
                row("supersession_stands", &[rec, rec], d, false, false),
                row("tainted", &[rec], c, false, false),
                row("thin", &[rec], c, false, false),
            ],
        ),
    ];
    for (name, rows) in want {
        assert_eq!(table(name), rows, "{name}");
    }
}

#[test]
fn each_rule_is_of_the_kind_the_design_names() {
    // Design 9: anything that must be blockable is a default rule. Two rules
    // are fixed: recall's `hit`, since hits are picked by fixed rules, not
    // the calling model (design 3, item 19; contract, reading 49), and the
    // standing set's `demote`, one step however many supersessions stand,
    // which blocks the Disputed mark (reading 47). No run tells a fixed rule
    // that nothing overturns, blocks or outranks from a default one, and the
    // checker's overturn-on-fixed rests on the kind, so each is pinned here.
    let mut fixed = Vec::new();
    let mut default = 0;
    for name in SETS {
        for r in load(name).rules() {
            match r.kind {
                RuleKind::Fixed => fixed.push(format!("{name}:{}", r.id)),
                RuleKind::Default => default += 1,
            }
        }
    }
    fixed.sort();
    assert_eq!(fixed, ["recall:hit", "standing:demote"]);
    assert_eq!(default, 27);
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
    // the read scope; repeats count once per record per day; the tool kinds
    // that bring outside content (design 5; contract, reading 46); and the
    // two normalisations, CRLF and lone CR to LF and runs of U+0020 to one
    // for quotes, and the same with U+0020 and LF trimmed at both ends for
    // witnesses (design 5; foundation 12, question 8; reading 65).
    let want = BTreeMap::from([
        (
            "compare_norm".to_string(),
            list("norm", &["collapse-u0020", "crlf-and-cr-to-lf"]),
        ),
        ("day_secs".to_string(), Param::Integer(86_400)),
        ("max_other".to_string(), Param::Integer(3)),
        ("min_words".to_string(), Param::Integer(12)),
        (
            "taint_sources".to_string(),
            list("tool", &["outside-tool", "web-fetch", "web-search"]),
        ),
        (
            "witness_norm".to_string(),
            list(
                "norm",
                &["collapse-u0020", "crlf-and-cr-to-lf", "trim-u0020-lf"],
            ),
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

/// The links set's predicates that name a pair in their first two
/// arguments, which plain code writes with the lower record id first.
const PAIRS: [&str; 8] = [
    "confirmed",
    "in_force",
    "joint_use",
    "moved",
    "proposed",
    "retired",
    "shared_kind",
    "verified_between",
];

/// Whether every pair an atom of the links set names is written with the
/// lower record id first.
fn lower_first(atom: &Atom) -> bool {
    !PAIRS.contains(&atom.predicate()) || atom.args()[0] < atom.args()[1]
}

#[test]
fn each_links_case_writes_a_pair_lower_id_first() {
    // The links set joins on a pair as written and keys
    // confirmed-or-retired by it, so one pair written both ways round would
    // be two links, one perhaps confirmed and the other retired. Plain code
    // writes each pair with the lower record id first (contract, reading
    // 67), and so does every case, in its facts, its held atoms and its
    // why-not heads.
    let declared: BTreeSet<String> = load("links")
        .predicates()
        .values()
        .filter(|p| p.args.len() >= 2)
        .map(|p| p.name.clone())
        .collect();
    assert_eq!(declared, PAIRS.map(String::from).into());
    let mut pairs = 0;
    for case in cases("links") {
        let heads = case.why_not.iter().map(|q| &q.head);
        for atom in case.facts.iter().chain(&case.held).chain(heads) {
            assert!(lower_first(atom), "{}: {atom}", case.name);
            pairs += usize::from(PAIRS.contains(&atom.predicate()));
        }
    }
    assert!(pairs > 50, "{pairs}");
    // A pair written the other way round is refused.
    let b_a = Atom::new(["proposed", "sha256:3b", "sha256:3a"].map(String::from));
    assert!(!lower_first(&b_a));
}

#[test]
fn each_set_s_limits_are_the_contract_s_drafts() {
    // Reading 52: 100,000 of each for a batch of records or uses, 1,000,000
    // for a query or an idle-pass batch, and 0 for the decay windows, which
    // hold no rule. No case comes near them, so a limit cut down to what the
    // largest case needs would pass every other test, and any real batch one
    // record larger would then fail.
    for (name, n) in [
        ("decay", 0),
        ("evidence", 100_000),
        ("links", 1_000_000),
        ("place", 100_000),
        ("recall", 1_000_000),
        ("standing", 100_000),
    ] {
        let want = Limits {
            max_facts: n,
            max_candidates: n,
            max_held: n,
        };
        assert_eq!(load(name).limits(), want, "{name}");
    }
}

#[test]
fn each_place_and_its_also_entries_name_their_claim() {
    // The place set decides the claim whose address is in force and the act
    // whose "also" entries are (design 3; contract, reading 66). So each
    // held place names a claim of its source that the facts hold at its
    // address, or the record itself for the default; and each placed record
    // holds one `also`, naming the place's claim and source, or else an act
    // of the person's that sets only "also" entries, which moves neither
    // the place's address nor its source.
    let c = compiled("place");
    let (mut places, mut acts) = (0, 0);
    for case in cases("place") {
        let held = run(&facts_of(&c, &case)).unwrap().held();
        let fact = |p: &str, args: &[&str]| {
            case.facts.contains(&Atom::new(
                std::iter::once(p)
                    .chain(args.iter().copied())
                    .map(String::from),
            ))
        };
        let of = |p: &'static str| held.iter().filter(move |a| a.predicate() == p);
        for place in of("place") {
            places += 1;
            let at = format!("{} {place}", case.name);
            let [r, a, s, claim] = [0, 1, 2, 3].map(|i| place.args()[i].as_str());
            let named = match s {
                "default" => claim == r && fact("default_place", &[r, a]),
                "model" => fact("model_claim", &[r, claim, a]),
                _ => fact("person_claim", &[r, claim, a]),
            };
            assert!(named, "{at}");
            let also: Vec<&Atom> = of("also").filter(|x| x.args()[0] == r).collect();
            assert_eq!(also.len(), 1, "{at}: {also:?}");
            let [act, source] = [1, 2].map(|i| also[0].args()[i].as_str());
            if (act, source) != (claim, s) {
                acts += 1;
                assert!(
                    source == "person" && fact("person_also", &[r, act]),
                    "{at}: {}",
                    also[0]
                );
            }
        }
        for also in of("also") {
            let r = &also.args()[0];
            assert!(
                of("place").any(|p| &p.args()[0] == r),
                "{}: {also} with no place",
                case.name
            );
        }
    }
    assert!(places > 30 && acts > 5, "{places} {acts}");
}

#[test]
fn each_place_claim_and_act_names_one_record() {
    // `replaced`, `retracted` and `closed` name a claim or an act alone, so
    // each claim and each act of the person's that sets only "also" entries
    // names one record: a move of several records, or entries set on
    // several, is one claim or act per record (contract, reading 66;
    // foundation F8.3). `later_claim` joins two claims of one record by one
    // source, and `later_also` an act to a later claim or act of the
    // person's on its record; the other facts name a claim or an act.
    for case in cases("place") {
        let mut of: BTreeMap<&str, (&str, &str)> = BTreeMap::new();
        for f in &case.facts {
            let a: Vec<&str> = f.args().iter().map(String::as_str).collect();
            let named = match f.predicate() {
                "person_claim" => Some((a[1], (a[0], "person"))),
                "model_claim" => Some((a[1], (a[0], "model"))),
                "person_also" => Some((a[1], (a[0], "act"))),
                _ => None,
            };
            if let Some((c, at)) = named {
                let before = of.insert(c, at);
                assert!(before.is_none_or(|b| b == at), "{}: {f}", case.name);
            }
        }
        for f in &case.facts {
            let a: Vec<&str> = f.args().iter().map(String::as_str).collect();
            let ok = match f.predicate() {
                "default_place" | "person_claim" | "model_claim" | "person_also" => true,
                "later_claim" => matches!(
                    (of.get(a[0]), of.get(a[1])),
                    (Some(e), Some(c)) if e == c && e.1 != "act"
                ),
                "later_also" => matches!(
                    (of.get(a[0]), of.get(a[1])),
                    (Some(e), Some(c)) if e.1 == "act" && e.0 == c.0 && c.1 != "model"
                ),
                "other_session" => of.get(a[0]).is_some_and(|c| c.1 == "model"),
                _ => of.contains_key(a[0]),
            };
            assert!(ok, "{}: {f}", case.name);
        }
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

/// A hand-list entry's change to its file's text: `old` replaced at its one
/// occurrence, or with `after`, at its first occurrence after the end of
/// that text, as `tools/hand_mutants.py` makes it.
fn mutated(text: &str, entry: &toml::Table) -> String {
    let field = |k: &str| entry[k].as_str().unwrap();
    let start = match entry.get("after") {
        Some(a) => text.find(a.as_str().unwrap()).unwrap() + a.as_str().unwrap().len(),
        None => 0,
    };
    let at = start + text[start..].find(field("old")).unwrap();
    format!(
        "{}{}{}",
        &text[..at],
        field("new"),
        &text[at + field("old").len()..]
    )
}

/// The key positions of each predicate a conflict joins.
fn keys(form: &ConflictForm) -> Vec<(&str, BTreeSet<u64>)> {
    match form {
        ConflictForm::Functional { predicate, key } => {
            vec![(predicate.as_str(), key.iter().copied().collect())]
        }
        ConflictForm::Pair { a, b, key_a, key_b } => vec![
            (a.as_str(), key_a.iter().copied().collect()),
            (b.as_str(), key_b.iter().copied().collect()),
        ],
    }
}

/// The ways a change to a set's text changes the set, of the four
/// foundation 2.5 names: a default rule made fixed, an outranking pair
/// reversed, a conflict key widened, and a parameter moved by one (an
/// integer) or changed (a list), by name.
fn ways(before: &RuleSet, after: &RuleSet) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for r in before.rules() {
        if r.kind == RuleKind::Default
            && after
                .rules()
                .iter()
                .any(|a| a.id == r.id && a.kind == RuleKind::Fixed)
        {
            out.insert("fixed".to_string());
        }
    }
    for o in before.outranks() {
        let reversed = Outranks {
            higher: o.lower.clone(),
            lower: o.higher.clone(),
        };
        if after.outranks().contains(&reversed) {
            out.insert("reversed".to_string());
        }
    }
    for c in before.conflicts() {
        let Some(a) = after.conflicts().iter().find(|a| a.id == c.id) else {
            continue;
        };
        let (was, now) = (keys(&c.form), keys(&a.form));
        let wider = was.len() == now.len()
            && was
                .iter()
                .zip(&now)
                .all(|((p, k), (q, l))| p == q && k.is_subset(l))
            && was.iter().zip(&now).any(|((_, k), (_, l))| k != l);
        if wider {
            out.insert("widened".to_string());
        }
    }
    for (name, p) in before.params() {
        match (p, after.params().get(name)) {
            (Param::Integer(x), Some(Param::Integer(y))) if (x - y).abs() == 1 => {
                out.insert(format!("param:{name}"));
            }
            (Param::EnumList { .. }, Some(q)) if q != p => {
                out.insert(format!("param:{name}"));
            }
            _ => {}
        }
    }
    out
}

/// The ways a hand mutant must change a set: made fixed if it has a default
/// rule, reversed if it has an outranking pair, widened if some conflict's
/// key leaves out an argument, and each parameter.
fn needs(rs: &RuleSet) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    if rs.rules().iter().any(|r| r.kind == RuleKind::Default) {
        out.insert("fixed".to_string());
    }
    if !rs.outranks().is_empty() {
        out.insert("reversed".to_string());
    }
    let arity = |p: &str| rs.predicates()[p].args.len();
    if rs
        .conflicts()
        .iter()
        .any(|c| keys(&c.form).iter().any(|(p, k)| k.len() < arity(p)))
    {
        out.insert("widened".to_string());
    }
    out.extend(rs.params().keys().map(|n| format!("param:{n}")));
    out
}

#[test]
fn the_hand_list_changes_every_set_in_each_way_the_plan_names() {
    // Foundation 2.5: the hand list makes the changes removal cannot, a
    // default rule made fixed, an outranking pair reversed, a conflict key
    // widened and a parameter moved by one, and each set gets each that its
    // text allows (contract decide.md, section 8.4). Which test each must
    // fail is tools/hand_mutants.py's to check.
    let list = std::fs::read_to_string(repo().join("tools/hand_mutants.toml")).unwrap();
    let list: toml::Table = toml::from_str(&list).unwrap();
    let mut made: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for entry in list["mutant"].as_array().unwrap() {
        let entry = entry.as_table().unwrap();
        let file = entry["file"].as_str().unwrap();
        let Some(name) = file
            .strip_prefix("rules/")
            .and_then(|f| f.strip_suffix(".toml"))
        else {
            continue;
        };
        let text = std::fs::read_to_string(repo().join(file)).unwrap();
        let before = parse_toml(&text).unwrap();
        // A change the loader refuses is none of the four.
        let Ok(after) = parse_toml(&mutated(&text, entry)) else {
            continue;
        };
        made.entry(name.to_string())
            .or_default()
            .extend(ways(&before, &after));
    }
    let mut all_needs = BTreeMap::new();
    for name in SETS {
        let need = needs(&load(name));
        let got = made.remove(name).unwrap_or_default();
        let missing: Vec<&String> = need.difference(&got).collect();
        assert!(missing.is_empty(), "{name}: no hand mutant for {missing:?}");
        all_needs.insert(name, need);
    }
    // What the six sets allow: every set but the decay windows has a
    // default rule; four have outranking pairs; three a conflict key that
    // leaves out an argument, since the standing and links sets' keys name
    // every argument already; and fifteen parameters in all.
    let with = |way: &str| -> Vec<&str> {
        SETS.into_iter()
            .filter(|n| all_needs[n].contains(way))
            .collect()
    };
    assert_eq!(
        with("fixed"),
        ["evidence", "links", "place", "recall", "standing"]
    );
    assert_eq!(with("reversed"), ["evidence", "links", "place", "recall"]);
    assert_eq!(with("widened"), ["evidence", "place", "recall"]);
    let params: usize = all_needs
        .values()
        .map(|n| n.iter().filter(|w| w.starts_with("param:")).count())
        .sum();
    assert_eq!(params, 15);
}
