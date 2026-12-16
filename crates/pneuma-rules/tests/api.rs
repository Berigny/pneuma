//! The crate's public accessors, read back from one small set: what a
//! loaded set holds, what compiling keeps for the run, the facts, and how
//! codes and findings are written. The vectors decide every outcome; these
//! tests pin the views F1.3 builds on.

#![allow(clippy::unwrap_used)]

use std::collections::{BTreeMap, BTreeSet};

use pneuma_rules::{
    check, compile, hash, parse_toml, Atom, Conflict, ConflictForm, FactError, Finding, Limit,
    Limits, Lint, LoadCode, Outranks, Param, PartId, RuleKind, Subject, ENGINE_ID,
};

const SET: &str = r#"id = "pneuma-rules-api/0"
engine = "pneuma-reason/0"
enums = { thing = ["t1", "t2"] }
params = { min_n = 2, cap = "12", kinds = { enum = "thing", values = ["t2", "t1"] } }
limits = { max_facts = 10, max_candidates = 20, max_held = 30 }
predicate = [
  { name = "g", args = ["enum:thing"], origin = "checked" },
  { name = "n", args = ["enum:thing", "count"], origin = "checked" },
  { name = "p", args = ["enum:thing"], origin = "derived" },
  { name = "q", args = ["enum:thing"], origin = "derived" },
]
rule = [
  { id = "ra", kind = "default", head = ["p", "?t"], body = [["g", "?t"]] },
  { id = "rb", kind = "default", head = ["q", "?t"], body = [["g", "?t"]] },
  { id = "rc", kind = "default", head = ["q", "?t"], body = [["n", "?t", "?c"], ["at-least", "?c", "min_n"]] },
]
overturn = [
  { id = "o2", targets = ["ra", "rb"], body = [["n", "?t", "?c"], ["below", "?c", "cap"]] },
  { id = "o1", targets = ["ra"], body = [["g", "t2"]] },
]
conflict = [{ id = "pq", a = "p", b = "q", key_a = [0], key_b = [0] }]
outranks = [{ higher = "ra", lower = "rb" }, { higher = "rb", lower = "rc" }]
"#;

fn ids<'a>(items: impl IntoIterator<Item = &'a String>) -> Vec<&'a str> {
    items.into_iter().map(String::as_str).collect()
}

#[test]
fn a_loaded_set_holds_what_its_text_says() {
    let rs = parse_toml(SET).unwrap();
    assert_eq!(rs.id(), "pneuma-rules-api/0");
    assert_eq!(rs.engine(), ENGINE_ID);
    assert_eq!(ENGINE_ID, "pneuma-reason/0");
    assert_eq!(
        rs.enums(),
        &BTreeMap::from([(
            "thing".to_string(),
            BTreeSet::from(["t1".to_string(), "t2".to_string()])
        )])
    );
    assert_eq!(
        rs.params(),
        &BTreeMap::from([
            ("cap".to_string(), Param::Decimal("12".into())),
            (
                "kinds".to_string(),
                Param::EnumList {
                    enum_name: "thing".into(),
                    values: BTreeSet::from(["t1".into(), "t2".into()]),
                }
            ),
            ("min_n".to_string(), Param::Integer(2)),
        ])
    );
    assert_eq!(ids(rs.predicates().keys()), ["g", "n", "p", "q"]);
    assert_eq!(ids(rs.rules().iter().map(|r| &r.id)), ["ra", "rb", "rc"]);
    assert_eq!(ids(rs.overturns().iter().map(|o| &o.id)), ["o2", "o1"]);
    assert_eq!(ids(rs.conflicts().iter().map(|c| &c.id)), ["pq"]);
    let pair = |h: &str, l: &str| Outranks {
        higher: h.into(),
        lower: l.into(),
    };
    assert_eq!(rs.outranks(), [pair("ra", "rb"), pair("rb", "rc")]);
    let limits = Limits {
        max_facts: 10,
        max_candidates: 20,
        max_held: 30,
    };
    assert_eq!(rs.limits(), limits);
    let got: Vec<u64> = Limit::ALL.into_iter().map(|l| limits.get(l)).collect();
    assert_eq!(got, [10, 20, 30]);
}

#[test]
fn compiling_keeps_what_a_run_reads() {
    let rs = parse_toml(SET).unwrap();
    assert_eq!(check(&rs), []);
    let c = compile(rs.clone()).unwrap();
    assert_eq!(c.rule_set(), &rs);
    assert_eq!(c.id(), "pneuma-rules-api/0");
    assert_eq!(c.hash(), hash(&rs));
    assert_eq!(ids(c.rules().keys()), ["ra", "rb", "rc"]);
    assert_eq!(c.rules()["rc"].body.len(), 2);
    // Each rule's overturn conditions, sorted by id.
    assert_eq!(
        ids(c.overturns_for("ra").iter().map(|o| &o.id)),
        ["o1", "o2"]
    );
    assert_eq!(ids(c.overturns_for("rb").iter().map(|o| &o.id)), ["o2"]);
    assert!(c.overturns_for("rc").is_empty());
    assert_eq!(ids(c.conflicts().iter().map(|x| &x.id)), ["pq"]);
    // Declared pairs and their completion; nothing else.
    assert!(c.outranks("ra", "rb") && c.outranks("rb", "rc") && c.outranks("ra", "rc"));
    assert!(!c.outranks("rc", "ra") && !c.outranks("rb", "ra") && !c.outranks("ra", "ra"));
    assert_eq!(c.predicate("n").map(|p| p.args.len()), Some(2));
    assert!(c.predicate("zz").is_none());
}

#[test]
fn facts_are_a_checked_set() {
    let c = compile(parse_toml(SET).unwrap()).unwrap();
    let mut facts = c.facts();
    assert!(facts.is_empty());
    assert_eq!(facts.len(), 0);
    facts.insert(Atom::new(["g", "t1"])).unwrap();
    facts.insert(Atom::new(["g", "t1"])).unwrap();
    assert_eq!(facts.len(), 1);
    assert!(!facts.is_empty());
    let longest = "9".repeat(128);
    facts
        .insert(Atom::new(["n", "t2", longest.as_str()]))
        .unwrap();
    assert_eq!(facts.len(), 2);
    assert_eq!(
        facts
            .atoms()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["g(t1)".to_string(), format!("n(t2, {longest})")]
    );
    // A refused fact leaves the facts as they were.
    let refusals = [
        (
            Atom::new(["n", "t2", "9".repeat(129).as_str()]),
            FactError::BadValue,
        ),
        (Atom::new(["g", "t3"]), FactError::BadValue),
        (Atom::new(["g"]), FactError::BadAtom),
        (Atom::new(Vec::<String>::new()), FactError::BadAtom),
        (Atom::new(["p", "t1"]), FactError::NotGiven),
        (Atom::new(["zz", "t1"]), FactError::UnknownPredicate),
    ];
    for (atom, code) in refusals {
        assert_eq!(facts.insert(atom.clone()), Err(code), "{atom}");
        assert_eq!(c.fact_error(&atom), Some(code));
    }
    assert_eq!(facts.len(), 2);
    let shown = format!("{facts:?}");
    assert!(
        shown.contains("pneuma-rules-api/0") && shown.contains("\"t2\""),
        "{shown}"
    );
}

#[test]
fn atoms_give_back_their_parts() {
    let atom = Atom::new(["n", "?t", "3"]);
    assert_eq!(atom.to_string(), "n(?t, 3)");
    assert_eq!(atom.predicate(), "n");
    assert_eq!(atom.args(), ["?t", "3"]);
    assert_eq!(atom.variables().collect::<Vec<_>>(), ["?t"]);
    assert_eq!(atom.clone().into_parts(), atom.parts());
    assert_eq!(atom.into_parts(), ["n", "?t", "3"]);
    assert_eq!(Atom::default().to_string(), "()");
}

#[test]
fn codes_and_findings_are_written_as_the_contract_spells_them() {
    for lint in Lint::ALL {
        assert_eq!(lint.to_string(), lint.code());
    }
    for code in LoadCode::ALL {
        assert_eq!(code.to_string(), code.code());
    }
    for code in FactError::ALL {
        assert_eq!(code.to_string(), code.code());
    }
    for limit in Limit::ALL {
        assert_eq!(limit.to_string(), limit.code());
    }
    assert_eq!(
        [RuleKind::Fixed.to_string(), RuleKind::Default.to_string()],
        ["fixed", "default"]
    );
    let finding = |lint, part: &str| Finding {
        lint,
        part: Subject::Part(part.parse::<PartId>().unwrap()),
    };
    let a = finding(Lint::UnknownPredicate, "rule:r2");
    let b = finding(Lint::UnknownPredicate, "rule:r10");
    let c = finding(Lint::Loop, "rule:a");
    assert_eq!(a.to_string(), "unknown-predicate rule:r2");
    assert_eq!(
        Finding {
            lint: Lint::Loop,
            part: Subject::Predicate("p".into())
        }
        .to_string(),
        "loop predicate:p"
    );
    // By the lint's place in ALL, then by the part as written.
    assert_eq!(b.partial_cmp(&a), Some(std::cmp::Ordering::Less));
    assert_eq!(a.partial_cmp(&c), Some(std::cmp::Ordering::Less));
    assert_eq!(a.partial_cmp(&a.clone()), Some(std::cmp::Ordering::Equal));
}

#[test]
fn a_conflict_reads_each_side_s_key() {
    let a = |parts: &[&str]| Atom::new(parts.iter().copied());
    // A pair whose sides keep their keys at different positions.
    let pair = Conflict {
        id: "xy".into(),
        form: ConflictForm::Pair {
            a: "x".into(),
            b: "y".into(),
            key_a: vec![0],
            key_b: vec![1, 0],
        },
        may_be_undecided: false,
    };
    let x = a(&["x", "t1", "t2"]);
    let y = a(&["y", "t2", "t1"]);
    assert_eq!(pair.key_of(&x), Some(vec!["t1".to_string()]));
    assert_eq!(
        pair.key_of(&y),
        Some(vec!["t1".to_string(), "t2".to_string()])
    );
    assert_eq!(pair.key_of(&a(&["z", "t1", "t2"])), None);
    assert_eq!(pair.key_of(&a(&["y", "t1"])), None);
    let y1 = a(&["y", "t1", "t1"]);
    assert_eq!(
        pair.key_of(&y1),
        Some(vec!["t1".to_string(), "t1".to_string()])
    );
    assert!(!pair.joins(&x, &y), "keys of two lengths never meet");
    let narrow = Conflict {
        form: ConflictForm::Pair {
            a: "x".into(),
            b: "y".into(),
            key_a: vec![0],
            key_b: vec![1],
        },
        ..pair.clone()
    };
    assert!(narrow.joins(&x, &a(&["y", "t2", "t1"])));
    assert!(narrow.joins(&a(&["y", "t2", "t1"]), &x));
    assert!(!narrow.joins(&x, &a(&["y", "t1", "t2"])));
    assert!(!narrow.joins(&x, &a(&["x", "t1", "t1"])));
    assert!(!narrow.joins(&a(&["y", "t2", "t1"]), &a(&["y", "t3", "t1"])));
    // A functional conflict: two atoms of its predicate that differ, with
    // one key.
    let one = Conflict {
        id: "pick".into(),
        form: ConflictForm::Functional {
            predicate: "pick".into(),
            key: vec![0],
        },
        may_be_undecided: false,
    };
    let p1 = a(&["pick", "t1", "one"]);
    let p2 = a(&["pick", "t1", "two"]);
    assert_eq!(one.key_of(&p1), Some(vec!["t1".to_string()]));
    assert_eq!(one.key_of(&a(&["other", "t1", "one"])), None);
    assert_eq!(one.key_of(&a(&["pick"])), None);
    assert!(one.joins(&p1, &p2));
    assert!(!one.joins(&p1, &p1));
    assert!(!one.joins(&p1, &a(&["pick", "t2", "two"])));
    assert!(!one.joins(&p1, &a(&["other", "t1", "two"])));
    assert!(!one.joins(&a(&["other", "t1", "two"]), &p1));
}

/// A set under `pneuma-reason/1`: a claim, its conflict, and a request that
/// reads the claim's status (sections 1.2 and 1.4).
const STATUS_SET: &str = r#"id = "pneuma-rules-api-status/0"
engine = "pneuma-reason/1"
enums = { thing = ["t1", "t2"] }
params = {}
limits = { max_facts = 10, max_candidates = 20, max_held = 30 }
predicate = [
  { name = "a", args = ["enum:thing"], origin = "checked" },
  { name = "claim", args = ["enum:thing"], origin = "derived" },
  { name = "other", args = ["enum:thing"], origin = "derived" },
  { name = "ask", args = ["enum:thing"], origin = "request" },
]
rule = [
  { id = "rc", kind = "default", head = ["claim", "?t"], body = [["a", "?t"]] },
  { id = "ro", kind = "default", head = ["other", "t2"], body = [] },
  { id = "rk", kind = "default", head = ["ask", "?t"], body = [["unknown:claim", "?t"], ["a", "?t"]] },
]
conflict = [{ id = "co", a = "claim", b = "other", key_a = [0], key_b = [0], may_be_undecided = true }]
outranks = [{ higher = "ro", lower = "rc" }]
"#;

#[test]
fn a_set_names_the_engine_it_runs_under() {
    use pneuma_rules::{run, Engine, Origin, Status};
    let a = |parts: &[&str]| Atom::new(parts.iter().copied());
    assert_eq!(
        Engine::ALL.map(Engine::code),
        ["pneuma-reason/0", "pneuma-reason/1"]
    );
    assert_eq!(Engine::parse("pneuma-reason/1"), Some(Engine::Reason1));
    assert_eq!(Engine::parse("pneuma-reason/2"), None);
    assert_eq!(Engine::Reason1.to_string(), "pneuma-reason/1");
    assert_eq!(Origin::Request.code(), "request");
    assert!(!Origin::Request.is_given());

    let rs = parse_toml(STATUS_SET).unwrap();
    assert_eq!(rs.engine(), "pneuma-reason/1");
    assert_eq!(rs.engine_kind(), Engine::Reason1);
    assert_eq!(rs.predicates()["ask"].origin, Origin::Request);
    let status = a(&["unknown:claim", "?t"]);
    assert_eq!(status.status(), Some((Status::Unknown, "claim")));
    assert_eq!(status.claim(), Some(a(&["claim", "?t"])));
    assert!(status.is_test() && !status.is_comparison());
    assert_eq!(
        a(&["unresolved:claim", "t1"]).status(),
        Some((Status::Unresolved, "claim"))
    );
    assert_eq!(a(&["claim", "t1"]).status(), None);
    assert_eq!(a(&["claim", "t1"]).claim(), None);
    assert!(!a(&["claim", "t1"]).is_test());

    // The same text under pneuma-reason/0 is refused, and so is its
    // request alone; the hash carries the engine.
    let zero = STATUS_SET.replace("pneuma-reason/1", "pneuma-reason/0");
    assert_eq!(
        parse_toml(&zero).unwrap_err().codes(),
        [LoadCode::BadValue, LoadCode::BadAtom]
    );
    assert_ne!(
        hash(&parse_toml(SET).unwrap()),
        hash(&parse_toml(&SET.replace("pneuma-reason/0", "pneuma-reason/1")).unwrap())
    );

    // t1's claim is held, so not unknown; t2's is outranked by its
    // opposite, so not unknown either; nothing asks.
    let c = compile(rs).unwrap();
    assert_eq!((c.stage("claim"), c.stage("ask")), (Some(1), Some(2)));
    let mut facts = c.facts();
    facts.insert(a(&["a", "t1"])).unwrap();
    facts.insert(a(&["a", "t2"])).unwrap();
    let r = run(&facts).unwrap();
    assert_eq!(
        r.held(),
        BTreeSet::from([a(&["claim", "t1"]), a(&["other", "t2"])])
    );
    assert_eq!(r.why(&a(&["unknown:claim", "t1"])), None);
}

/// A set reading a client's reported facts (reading 73): a session's
/// reported parent keys a family, and the use's check admits the item.
const REPORTED_SET: &str = r#"
id = "pneuma-rules-reported/0"
engine = "pneuma-reason/1"
enums = { thing = ["t1", "t2"] }
limits = { max_facts = 10, max_candidates = 20, max_held = 30 }
predicate = [
  { name = "same_family", args = ["enum:thing"], origin = "reported" },
  { name = "quote_match", args = ["enum:thing"], origin = "checked" },
  { name = "item", args = ["enum:thing"], origin = "derived", counted = true },
]
rule = [
  { id = "ri", kind = "default", head = ["item", "?t"], body = [["quote_match", "?t"], ["same_family", "?t"]] },
]
"#;

#[test]
fn a_reported_fact_is_given_under_the_second_engine_alone() {
    use pneuma_rules::{run, Origin};
    let a = |parts: &[&str]| Atom::new(parts.iter().copied());
    assert_eq!(Origin::Reported.code(), "reported");
    assert!(Origin::Reported.is_given());
    assert_eq!(
        Origin::ALL.map(Origin::code),
        ["checked", "inferred", "derived", "request", "reported"]
    );

    let rs = parse_toml(REPORTED_SET).unwrap();
    assert_eq!(rs.predicates()["same_family"].origin, Origin::Reported);
    assert_eq!(check(&rs), []);
    let c = compile(rs).unwrap();
    let mut facts = c.facts();
    facts.insert(a(&["same_family", "t1"])).unwrap();
    facts.insert(a(&["quote_match", "t1"])).unwrap();
    facts.insert(a(&["quote_match", "t2"])).unwrap();
    let r = run(&facts).unwrap();
    assert_eq!(r.held(), BTreeSet::from([a(&["item", "t1"])]));

    // Under pneuma-reason/0 a reported fact is refused; alone it admits
    // no counted conclusion.
    let zero = REPORTED_SET.replace("pneuma-reason/1", "pneuma-reason/0");
    assert_eq!(parse_toml(&zero).unwrap_err().codes(), [LoadCode::BadValue]);
    let alone = REPORTED_SET.replace(r#"["quote_match", "?t"], "#, "");
    let findings = check(&parse_toml(&alone).unwrap());
    assert_eq!(
        findings.iter().map(|f| f.to_string()).collect::<Vec<_>>(),
        ["inferred-only-counted rule:ri"]
    );
}
