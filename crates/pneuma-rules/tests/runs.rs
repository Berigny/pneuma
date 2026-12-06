//! Foundation step F1.3 against `spikes/vectors/reason/conformance.json`
//! (`docs/contracts/reason.md`, sections 3 to 5 and 7):
//!
//! - every X case's run gives its held atoms, undecided records and trace,
//!   or its error, and its why and why-not answers;
//! - X12's removals give their runs;
//! - every case gives the same outcome under every order of its rules,
//!   facts, overturn conditions, conflicts and outranking pairs (every
//!   permutation up to 8 items, else 2,000 seeded ones), and under 2,000
//!   seeded orders of every list at once;
//! - a limit passed or a clash of fixed rules concludes nothing, and each
//!   limit decides a case;
//! - why and why not answer from the trace: what they name is in it.

// Reads the vector files from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::PathBuf;

use pneuma_rules::{
    check, compile, hash, parse_toml, run, Atom, Compiled, ConflictForm, Fate, Limit, Param,
    RuleSet, RunError, Why, WhyNot,
};
use serde_json::{json, Value};

fn cases() -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../spikes/vectors/reason/conformance.json");
    let value: Value =
        serde_json::from_slice(&std::fs::read(path).expect("vector file")).expect("vector JSON");
    assert_eq!(value["contract"], "reason");
    value["cases"].as_array().expect("cases").clone()
}

fn name(case: &Value) -> &str {
    case["name"].as_str().expect("name")
}

/// A rule set's text: its lines, each ending in a line feed.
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

/// One case's input: the facts in their given order, and the queries.
struct Input {
    facts: Vec<Atom>,
    why: Vec<Atom>,
    why_not: Vec<(String, Atom)>,
}

fn input(case: &Value) -> Input {
    let i = &case["input"];
    Input {
        facts: atoms(&i["facts"]),
        why: atoms(&i["why"]),
        why_not: i["why_not"]
            .as_array()
            .map(|qs| {
                qs.iter()
                    .map(|q| (q["rule"].as_str().unwrap().to_string(), atom(&q["head"])))
                    .collect()
            })
            .unwrap_or_default(),
    }
}

fn findings(rs: &RuleSet) -> Value {
    Value::Array(
        check(rs)
            .iter()
            .map(|f| json!({"lint": f.lint.code(), "part": f.part.to_string()}))
            .collect(),
    )
}

/// A set's lints, and the set compiled when the checker accepts it.
fn checked(rs: RuleSet) -> (Value, Option<Compiled>) {
    let lints = findings(&rs);
    let compiled = compile(rs).ok();
    (lints, compiled)
}

/// A case's set read and checked once, ready to answer for any order of
/// its facts.
enum Prepared {
    /// An X case: its id, hash and lints, and its set when accepted.
    Case {
        head: Value,
        compiled: Option<Box<Compiled>>,
    },
    /// An X12 case: its parts, and for each part the parts left, the lints
    /// and the set without it when accepted.
    Removals {
        parts: Vec<String>,
        without: Vec<(Value, Option<Compiled>)>,
    },
}

fn prepare(case: &Value, rs: RuleSet) -> Prepared {
    let names =
        |rs: &RuleSet| -> Vec<String> { rs.parts().iter().map(ToString::to_string).collect() };
    if name(case).starts_with("X12") {
        let without = rs
            .parts()
            .iter()
            .map(|part| {
                let less = rs.without(part);
                let mut entry = json!({"part": part.to_string(), "parts": names(&less)});
                let (lints, compiled) = checked(less);
                entry["lints"] = lints;
                (entry, compiled)
            })
            .collect();
        return Prepared::Removals {
            parts: names(&rs),
            without,
        };
    }
    let mut head = json!({"id": rs.id(), "hash": hash(&rs)});
    let (lints, compiled) = checked(rs);
    head["lints"] = lints;
    if let Some(c) = &compiled {
        assert_eq!(head["hash"], c.hash());
    }
    Prepared::Case {
        head,
        compiled: compiled.map(Box::new),
    }
}

fn facts_of<'c>(c: &'c Compiled, atoms: &[Atom]) -> pneuma_rules::Facts<'c> {
    let mut facts = c.facts();
    for fact in atoms {
        facts.insert(fact.clone()).expect("a vector fact");
    }
    facts
}

/// A case's expectation, as the generator writes it. For an X case
/// (`evaluate`): the id, hash and lints, and for an accepted set the run or
/// its error, and the why and why-not answers. For an X12 case: the parts,
/// and for each part the parts left, the lints, and for an accepted set its
/// held atoms and undecided records, or its error (`summary`).
fn answer(p: &Prepared, input: &Input) -> Value {
    match p {
        Prepared::Case { head, compiled } => {
            let mut out = head.clone();
            let Some(c) = compiled else {
                return out;
            };
            match run(&facts_of(c, &input.facts)) {
                Err(error) => out["run"] = json!({"error": error}),
                Ok(r) => {
                    out["run"] = serde_json::to_value(&r).unwrap();
                    if !input.why.is_empty() {
                        out["why"] = input.why.iter().map(|a| json!(r.why(a))).collect();
                    }
                    if !input.why_not.is_empty() {
                        out["why_not"] = input
                            .why_not
                            .iter()
                            .map(|(rule, head)| json!(r.why_not(rule, head)))
                            .collect();
                    }
                }
            }
            out
        }
        Prepared::Removals { parts, without } => {
            let without: Vec<Value> = without
                .iter()
                .map(|(entry, compiled)| {
                    let mut entry = entry.clone();
                    if let Some(c) = compiled {
                        entry["run"] = match run(&facts_of(c, &input.facts)) {
                            Err(error) => json!({"error": error}),
                            Ok(r) => json!({"held": r.held(), "undecided": r.undecided()}),
                        };
                    }
                    entry
                })
                .collect();
            json!({"parts": parts, "without": without})
        }
    }
}

fn outcome(case: &Value, rs: RuleSet, input: &Input) -> Value {
    answer(&prepare(case, rs), input)
}

#[test]
fn every_case_gives_its_run_why_and_why_not() {
    let mut fates = BTreeSet::new();
    let mut reasons = BTreeSet::new();
    let mut errors = BTreeSet::new();
    let mut runs = 0;
    for case in cases() {
        let rs = parse_toml(&text(&case)).unwrap();
        let input = input(&case);
        let got = outcome(&case, rs, &input);
        assert_eq!(got, case["expect"], "{}", name(&case));
        if let Some(r) = got.get("run") {
            runs += 1;
            for st in r["trace"].as_array().into_iter().flatten() {
                for c in st["candidates"].as_array().unwrap() {
                    fates.insert(c["fate"].as_str().unwrap().to_string());
                }
            }
            if let Some(code) = r["error"]["code"].as_str() {
                errors.insert(code.to_string());
            }
        }
        for answer in got["why_not"].as_array().into_iter().flatten() {
            reasons.insert(answer["reason"].as_str().unwrap().to_string());
        }
    }
    assert!(runs >= 50, "only {runs} runs");
    let all = |codes: &[&str]| codes.iter().map(|c| c.to_string()).collect::<BTreeSet<_>>();
    let fate_codes: Vec<&str> = Fate::ALL.iter().map(|f| f.code()).collect();
    assert_eq!(fates, all(&fate_codes), "a fate no case gives");
    assert_eq!(reasons, all(&WhyNot::ALL), "a why-not reason no case gives");
    assert_eq!(errors, all(&RunError::ALL), "a run error no case gives");
}

#[test]
fn a_run_that_fails_concludes_nothing() {
    // X11 passes max_candidates at stage 5, X21 has two fixed rules clash at
    // stage 2 after stage 1 held a head, X21-held passes max_held and
    // X21-facts max_facts: each gives its error and no run at all.
    let want = [
        ("X11", "limit", 5),
        ("X21", "fixed-conflict", 2),
        ("X21-held", "limit", 2),
        ("X21-facts", "limit", 0),
    ];
    let all = cases();
    for (case_name, code, stage) in want {
        let case = all.iter().find(|c| name(c) == case_name).unwrap();
        let compiled = compile(parse_toml(&text(case)).unwrap()).unwrap();
        let mut facts = compiled.facts();
        for fact in input(case).facts {
            facts.insert(fact).unwrap();
        }
        let err = run(&facts).expect_err(case_name);
        assert_eq!((err.code(), err.stage()), (code, stage), "{case_name}");
        assert_eq!(json!(err), case["expect"]["run"]["error"], "{case_name}");
        assert!(!err.to_string().is_empty());
    }
}

/// What the rules decide in one named case, and nothing else: its lints,
/// and its held atoms and undecided records or its error, compared with
/// the file's, as X12 compares a removal.
///
/// The hand list (`tools/hand_mutants.toml`; contract, "Mutants") changes
/// one line of a case's rule text in `conformance.json` and names the
/// case's test here, which must then fail. A change of text always moves
/// the hash, so these tests leave the id and hash out: a mutant fails here
/// only by changing what the rules decide.
fn decides_as_written(case_name: &str) {
    let case = cases()
        .into_iter()
        .find(|c| name(c) == case_name)
        .unwrap_or_else(|| panic!("no case {case_name}"));
    let expect = &case["expect"];
    let (lints, compiled) = checked(parse_toml(&text(&case)).unwrap());
    assert_eq!(lints, expect["lints"], "{case_name}: lints");
    let c = compiled.unwrap_or_else(|| panic!("{case_name}: refused"));
    let got = match run(&facts_of(&c, &input(&case).facts)) {
        Err(error) => json!({"error": error}),
        Ok(r) => json!({"held": r.held(), "undecided": r.undecided()}),
    };
    let want = match expect["run"].get("error") {
        Some(error) => json!({"error": error}),
        None => json!({"held": expect["run"]["held"], "undecided": expect["run"]["undecided"]}),
    };
    assert_eq!(got, want, "{case_name}");
}

#[test]
fn x3_decides_as_written() {
    // The hand list reverses the outranking pair ra > rb.
    decides_as_written("X3");
}

#[test]
fn x5_a_decides_as_written() {
    // The hand list makes the default rule q_no fixed.
    decides_as_written("X5-a");
}

#[test]
fn x23_decides_as_written() {
    // The hand list moves the parameter min_n from 2 to 3.
    decides_as_written("X23");
}

#[test]
fn x24_decides_as_written() {
    // The hand list widens the conflict gc's key from [0] to [0, 1].
    decides_as_written("X24");
}

#[test]
fn each_limit_decides_a_case() {
    // Contract, "Ablation": with the limit raised to 2^53 - 1, the case it
    // stopped runs to the end.
    let all = cases();
    for (limit, case_name) in [
        (Limit::MaxFacts, "X21-facts"),
        (Limit::MaxCandidates, "X11"),
        (Limit::MaxHeld, "X21-held"),
    ] {
        let case = all.iter().find(|c| name(c) == case_name).unwrap();
        let rs = parse_toml(&text(case)).unwrap();
        let mut limits = rs.limits();
        assert_eq!(
            case["expect"]["run"]["error"]["limit"],
            limit.code(),
            "{case_name}"
        );
        match limit {
            Limit::MaxFacts => limits.max_facts = (1 << 53) - 1,
            Limit::MaxCandidates => limits.max_candidates = (1 << 53) - 1,
            Limit::MaxHeld => limits.max_held = (1 << 53) - 1,
        }
        let raised = parse_toml(&render(&Spec::of(&rs, limits))).unwrap();
        let compiled = compile(raised).unwrap();
        let mut facts = compiled.facts();
        for fact in input(case).facts {
            facts.insert(fact).unwrap();
        }
        let r = run(&facts).unwrap_or_else(|e| panic!("{case_name}: {e}"));
        assert!(!r.held().is_empty(), "{case_name}");
    }
}

#[test]
fn why_and_why_not_name_only_what_the_trace_holds() {
    // X18 asks every reason; each answer's candidates are entries of the
    // trace, and each held head's support is its held candidates there.
    for case in cases()
        .iter()
        .filter(|c| c["input"].get("why").is_some() || c["input"].get("why_not").is_some())
    {
        let compiled = compile(parse_toml(&text(case)).unwrap()).unwrap();
        let input = input(case);
        let mut facts = compiled.facts();
        for fact in &input.facts {
            facts.insert(fact.clone()).unwrap();
        }
        let r = run(&facts).unwrap();
        let in_trace = |c: &pneuma_rules::Candidate| {
            r.trace().stages.iter().any(|st| st.candidates.contains(c))
        };
        for a in &input.why {
            match r.why(a) {
                Some(Why::Held { stage, by }) => {
                    assert!(!by.is_empty() && by.iter().all(in_trace), "{}", name(case));
                    assert!(by.iter().all(|c| c.fate == Fate::Held && c.head == *a));
                    let st = &r.trace().stages[usize::try_from(stage).unwrap() - 1];
                    assert!(st.held.contains(a), "{}", name(case));
                }
                Some(Why::Undecided { stage, rules, .. }) => {
                    let st = &r.trace().stages[usize::try_from(stage).unwrap() - 1];
                    assert!(st
                        .undecided
                        .iter()
                        .any(|u| u.atom() == *a && u.rules == rules));
                }
                Some(Why::Given) => assert!(r.facts().contains(a)),
                None => assert!(!r.held().contains(a) && !r.facts().contains(a)),
            }
        }
        for (rule, head) in &input.why_not {
            if let WhyNot::Refused { candidates } = r.why_not(rule, head) {
                assert!(!candidates.is_empty() && candidates.iter().all(in_trace));
                assert!(candidates
                    .iter()
                    .all(|c| c.rule == *rule && c.head == *head && c.fate != Fate::Held));
            }
        }
    }
}

#[test]
fn each_stage_of_the_trace_is_a_stage_of_the_set() {
    // Section 3.1, read back through the set's accessors: given predicates
    // are stage 0, derived ones run from 1 with none skipped, every rule and
    // overturn condition reads only earlier stages, and a run's trace has
    // one entry for each stage, naming its predicates.
    let mut runs = 0;
    for case in cases().iter().filter(|c| !name(c).starts_with("X12")) {
        let Ok(c) = compile(parse_toml(&text(case)).unwrap()) else {
            continue;
        };
        let at = |p: &str| c.stage(p).unwrap_or_else(|| panic!("{}: {p}", name(case)));
        for (p, decl) in c.rule_set().predicates() {
            assert_eq!(at(p) == 0, decl.origin.is_given(), "{}: {p}", name(case));
            if at(p) > 0 {
                assert!(c.stage_predicates(at(p)).contains(p), "{}", name(case));
            }
        }
        assert_eq!(c.stage("no-such-predicate"), None);
        assert!(c.stage_predicates(0).is_empty());
        assert!(c.stage_predicates(c.stages() + 1).is_empty());
        for s in 1..=c.stages() {
            assert!(!c.stage_predicates(s).is_empty(), "{}: {s}", name(case));
        }
        let read = |a: &Atom| match a.undecided_conflict() {
            Some(id) => c
                .conflicts()
                .iter()
                .find(|k| k.id == id)
                .map(|k| k.predicates().into_iter().map(&at).max().unwrap()),
            None if a.is_comparison() => None,
            None => Some(at(a.predicate())),
        };
        for (id, rule) in c.rules() {
            let head = at(rule.head.predicate());
            let bodies = rule
                .body
                .iter()
                .chain(c.overturns_for(id).iter().flat_map(|o| o.body.iter()));
            for a in bodies {
                assert!(read(a).is_none_or(|s| s < head), "{}: {id} {a}", name(case));
            }
        }
        let input = input(case);
        if let Ok(r) = run(&facts_of(&c, &input.facts)) {
            runs += 1;
            let stages = &r.trace().stages;
            assert_eq!(stages.len(), usize::try_from(c.stages()).unwrap());
            for (n, st) in (1..).zip(stages) {
                assert_eq!(st.stage, n);
                assert_eq!(st.predicates, c.stage_predicates(n), "{}", name(case));
            }
        }
    }
    assert!(runs > 40, "{runs}");
}

// ---------------------------------------------------------------------------
// Orders: a set written back as TOML with its lists in another order.

/// A loaded set as plain lists, in the order a text writes them.
#[derive(Clone)]
struct Spec {
    id: String,
    enums: Vec<(String, Vec<String>)>,
    params: Vec<(String, Param, Vec<String>)>,
    predicates: Vec<pneuma_rules::Predicate>,
    rules: Vec<(pneuma_rules::Rule, Vec<Atom>)>,
    overturns: Vec<(pneuma_rules::Overturn, Vec<String>, Vec<Atom>)>,
    conflicts: Vec<pneuma_rules::Conflict>,
    outranks: Vec<pneuma_rules::Outranks>,
    limits: pneuma_rules::Limits,
}

impl Spec {
    fn of(rs: &RuleSet, limits: pneuma_rules::Limits) -> Spec {
        Spec {
            id: rs.id().to_string(),
            enums: rs
                .enums()
                .iter()
                .map(|(n, vs)| (n.clone(), vs.iter().cloned().collect()))
                .collect(),
            params: rs
                .params()
                .iter()
                .map(|(n, p)| {
                    let values = match p {
                        Param::EnumList { values, .. } => values.iter().cloned().collect(),
                        _ => Vec::new(),
                    };
                    (n.clone(), p.clone(), values)
                })
                .collect(),
            predicates: rs.predicates().values().cloned().collect(),
            rules: rs
                .rules()
                .iter()
                .map(|r| (r.clone(), r.body.iter().cloned().collect()))
                .collect(),
            overturns: rs
                .overturns()
                .iter()
                .map(|o| {
                    (
                        o.clone(),
                        o.targets.iter().cloned().collect(),
                        o.body.iter().cloned().collect(),
                    )
                })
                .collect(),
            conflicts: rs.conflicts().to_vec(),
            outranks: rs.outranks().to_vec(),
            limits,
        }
    }
}

fn q(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn qs<'a>(items: impl IntoIterator<Item = &'a String>) -> String {
    let items: Vec<String> = items.into_iter().map(|s| q(s)).collect();
    format!("[{}]", items.join(", "))
}

fn atom_text(a: &Atom) -> String {
    qs(a.parts())
}

fn body_text(body: &[Atom]) -> String {
    let items: Vec<String> = body.iter().map(atom_text).collect();
    format!("[{}]", items.join(", "))
}

fn keys(k: &[u64]) -> String {
    let items: Vec<String> = k.iter().map(u64::to_string).collect();
    format!("[{}]", items.join(", "))
}

/// The set as TOML 1.0 text: inline tables, one entry of an array per line,
/// every list in the spec's order.
fn render(s: &Spec) -> String {
    let mut t = String::new();
    writeln!(t, "id = {}", q(&s.id)).unwrap();
    writeln!(t, "engine = \"pneuma-reason/0\"").unwrap();
    if !s.enums.is_empty() {
        let items: Vec<String> = s
            .enums
            .iter()
            .map(|(n, vs)| format!("{n} = {}", qs(vs)))
            .collect();
        writeln!(t, "enums = {{ {} }}", items.join(", ")).unwrap();
    }
    if !s.params.is_empty() {
        let items: Vec<String> = s
            .params
            .iter()
            .map(|(n, p, values)| match p {
                Param::Integer(i) => format!("{n} = {i}"),
                Param::Decimal(d) => format!("{n} = {}", q(d)),
                Param::EnumList { enum_name, .. } => {
                    format!(
                        "{n} = {{ enum = {}, values = {} }}",
                        q(enum_name),
                        qs(values)
                    )
                }
            })
            .collect();
        writeln!(t, "params = {{ {} }}", items.join(", ")).unwrap();
    }
    let l = s.limits;
    writeln!(
        t,
        "limits = {{ max_facts = {}, max_candidates = {}, max_held = {} }}",
        l.max_facts, l.max_candidates, l.max_held
    )
    .unwrap();
    let section = |t: &mut String, key: &str, lines: Vec<String>| {
        if !lines.is_empty() {
            writeln!(t, "{key} = [").unwrap();
            for line in lines {
                writeln!(t, "  {line},").unwrap();
            }
            writeln!(t, "]").unwrap();
        }
    };
    section(
        &mut t,
        "predicate",
        s.predicates
            .iter()
            .map(|p| {
                let args: Vec<String> = p.args.iter().map(ToString::to_string).collect();
                format!(
                    "{{ name = {}, args = {}, origin = {}, model_writable = {}, counted = {} }}",
                    q(&p.name),
                    qs(&args),
                    q(p.origin.code()),
                    p.model_writable,
                    p.counted
                )
            })
            .collect(),
    );
    section(
        &mut t,
        "rule",
        s.rules
            .iter()
            .map(|(r, body)| {
                format!(
                    "{{ id = {}, kind = {}, head = {}, body = {} }}",
                    q(&r.id),
                    q(r.kind.code()),
                    atom_text(&r.head),
                    body_text(body)
                )
            })
            .collect(),
    );
    section(
        &mut t,
        "overturn",
        s.overturns
            .iter()
            .map(|(o, targets, body)| {
                format!(
                    "{{ id = {}, targets = {}, body = {} }}",
                    q(&o.id),
                    qs(targets),
                    body_text(body)
                )
            })
            .collect(),
    );
    section(
        &mut t,
        "conflict",
        s.conflicts
            .iter()
            .map(|c| match &c.form {
                ConflictForm::Functional { predicate, key } => format!(
                    "{{ id = {}, predicate = {}, key = {}, may_be_undecided = {} }}",
                    q(&c.id),
                    q(predicate),
                    keys(key),
                    c.may_be_undecided
                ),
                ConflictForm::Pair { a, b, key_a, key_b } => format!(
                    "{{ id = {}, a = {}, b = {}, key_a = {}, key_b = {}, may_be_undecided = {} }}",
                    q(&c.id),
                    q(a),
                    q(b),
                    keys(key_a),
                    keys(key_b),
                    c.may_be_undecided
                ),
            })
            .collect(),
    );
    section(
        &mut t,
        "outranks",
        s.outranks
            .iter()
            .map(|p| format!("{{ higher = {}, lower = {} }}", q(&p.higher), q(&p.lower)))
            .collect(),
    );
    t
}

/// A seeded stream (splitmix64), so every order a test tries is the same
/// on every run.
struct Stream(u64);

impl Stream {
    fn new(label: &str) -> Stream {
        // FNV-1a of the label: a fixed seed per case and list.
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in label.bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
        Stream(h)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = usize::try_from(self.next() % (i as u64 + 1)).unwrap();
            items.swap(i, j);
        }
    }
}

/// Every permutation of a list up to this many items, else `SEEDED` seeded
/// ones (foundation 2.5), and `AT_ONCE` seeded orders of every list at once
/// per case. The release build, which CI runs, tries the plan's counts. An
/// unoptimised build, which cargo-mutants runs, would take minutes over
/// X12-x18's removals alone, so it tries every permutation up to 5 items
/// and 64 seeded orders beyond, as the generator does.
const EVERY_UP_TO: usize = if cfg!(debug_assertions) { 5 } else { 8 };
const SEEDED: usize = if cfg!(debug_assertions) { 64 } else { 2000 };
const AT_ONCE: usize = if cfg!(debug_assertions) { 16 } else { 64 };

/// Every permutation of `n` items, in lexicographic order.
fn every_permutation(n: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    let mut p: Vec<usize> = (0..n).collect();
    loop {
        out.push(p.clone());
        let Some(i) = (1..p.len()).rev().find(|&i| p[i - 1] < p[i]) else {
            return out;
        };
        let j = (i..p.len()).rev().find(|&j| p[j] > p[i - 1]).unwrap();
        p.swap(i - 1, j);
        p[i..].reverse();
    }
}

/// `count` seeded orders of `n` items.
fn seeded(n: usize, count: usize, label: &str) -> Vec<Vec<usize>> {
    let mut stream = Stream::new(label);
    (0..count)
        .map(|_| {
            let mut p: Vec<usize> = (0..n).collect();
            stream.shuffle(&mut p);
            p
        })
        .collect()
}

/// The orders a list of `n` items is tried in.
fn orders(n: usize, label: &str) -> Vec<Vec<usize>> {
    if n <= EVERY_UP_TO {
        every_permutation(n)
    } else {
        seeded(n, SEEDED, label)
    }
}

fn permuted<T: Clone>(items: &[T], order: &[usize]) -> Vec<T> {
    order.iter().map(|&i| items[i].clone()).collect()
}

/// The lists whose order carries no meaning that F1.3's tests permute one
/// at a time.
#[derive(Clone, Copy, Debug, PartialEq)]
enum List {
    Rules,
    Facts,
    Overturns,
    Outranks,
    Conflicts,
}

/// Each case, X12's or the others, under every order of one list, the
/// others as written. The facts' order needs no new set; every other list
/// is written back as TOML in its new order and read again.
fn each_order_of(list: List, x12: bool) {
    let mut lists = 0;
    for case in cases()
        .into_iter()
        .filter(|c| name(c).starts_with("X12") == x12)
    {
        let rs = parse_toml(&text(&case)).unwrap();
        let spec = Spec::of(&rs, rs.limits());
        let base = input(&case);
        let n = match list {
            List::Rules => spec.rules.len(),
            List::Facts => base.facts.len(),
            List::Overturns => spec.overturns.len(),
            List::Outranks => spec.outranks.len(),
            List::Conflicts => spec.conflicts.len(),
        };
        if n < 2 {
            continue;
        }
        lists += 1;
        let as_written = prepare(&case, rs);
        for order in orders(n, &format!("{}-{list:?}", name(&case))) {
            let got = if list == List::Facts {
                let i = Input {
                    facts: permuted(&base.facts, &order),
                    why: base.why.clone(),
                    why_not: base.why_not.clone(),
                };
                answer(&as_written, &i)
            } else {
                let mut s = spec.clone();
                match list {
                    List::Rules => s.rules = permuted(&s.rules, &order),
                    List::Overturns => s.overturns = permuted(&s.overturns, &order),
                    List::Outranks => s.outranks = permuted(&s.outranks, &order),
                    _ => s.conflicts = permuted(&s.conflicts, &order),
                }
                outcome(&case, parse_toml(&render(&s)).unwrap(), &base)
            };
            assert_eq!(
                got,
                case["expect"],
                "{} with {list:?} as {order:?}",
                name(&case)
            );
        }
    }
    assert!(lists > 0, "{list:?}: no case has two or more");
}

#[test]
fn every_order_of_the_rules() {
    each_order_of(List::Rules, false);
}

#[test]
fn every_order_of_the_facts() {
    each_order_of(List::Facts, false);
}

#[test]
fn every_order_of_the_overturn_conditions() {
    each_order_of(List::Overturns, false);
}

#[test]
fn every_order_of_the_outranking_pairs() {
    each_order_of(List::Outranks, false);
}

#[test]
fn every_order_of_the_conflicts() {
    each_order_of(List::Conflicts, false);
}

#[test]
fn x12_removals_in_every_order() {
    // X12-x5's and X12-x18's removals: every list of which their sets have
    // two items or more. Each has one outranking pair, and X18 one overturn
    // condition.
    for list in [List::Rules, List::Facts, List::Conflicts] {
        each_order_of(list, true);
    }
}

#[test]
fn every_list_shuffled_at_once() {
    // Seeded orders of every list at once: enums and their values,
    // parameters and enum-list values, predicates, rules and their bodies,
    // overturn conditions with their targets and bodies, conflicts,
    // outranking pairs and facts.
    for case in cases() {
        let rs = parse_toml(&text(&case)).unwrap();
        let spec = Spec::of(&rs, rs.limits());
        let base = input(&case);
        let mut stream = Stream::new(&format!("{}-all", name(&case)));
        for _ in 0..AT_ONCE {
            let mut s = spec.clone();
            let mut facts = base.facts.clone();
            stream.shuffle(&mut s.enums);
            for (_, values) in &mut s.enums {
                stream.shuffle(values);
            }
            stream.shuffle(&mut s.params);
            for (_, _, values) in &mut s.params {
                stream.shuffle(values);
            }
            stream.shuffle(&mut s.predicates);
            stream.shuffle(&mut s.rules);
            for (_, body) in &mut s.rules {
                stream.shuffle(body);
            }
            stream.shuffle(&mut s.overturns);
            for (_, targets, body) in &mut s.overturns {
                stream.shuffle(targets);
                stream.shuffle(body);
            }
            stream.shuffle(&mut s.conflicts);
            stream.shuffle(&mut s.outranks);
            stream.shuffle(&mut facts);
            let i = Input {
                facts,
                why: base.why.clone(),
                why_not: base.why_not.clone(),
            };
            let got = outcome(&case, parse_toml(&render(&s)).unwrap(), &i);
            assert_eq!(got, case["expect"], "{} shuffled", name(&case));
        }
    }
}

#[test]
fn orders_are_every_permutation_or_seeded() {
    assert_eq!(every_permutation(0), [Vec::<usize>::new()]);
    assert_eq!(every_permutation(3).len(), 6);
    let eight = every_permutation(8);
    assert_eq!(eight.len(), 40_320);
    assert_eq!(eight.iter().collect::<BTreeSet<_>>().len(), 40_320);
    assert_eq!(
        orders(EVERY_UP_TO, "x").len(),
        (1..=EVERY_UP_TO).product::<usize>()
    );
    let beyond = orders(EVERY_UP_TO + 4, "x");
    assert_eq!(beyond.len(), SEEDED);
    assert_eq!(beyond, orders(EVERY_UP_TO + 4, "x"), "seeded");
    assert_ne!(beyond, orders(EVERY_UP_TO + 4, "y"));
    assert!(beyond.iter().collect::<BTreeSet<_>>().len() > SEEDED - 10);
    if !cfg!(debug_assertions) {
        assert_eq!((EVERY_UP_TO, SEEDED), (8, 2000), "the plan's counts");
    }
}
