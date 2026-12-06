//! Foundation step F1.4: the rule engine's three properties
//! (`docs/contracts/reason.md`, section 4.8; foundation 5.2), the second
//! narrowed since it is false as the plan writes it (reading 17), each over
//! small rule sets proptest draws and over every set of
//! `spikes/vectors/reason/random.json`:
//!
//! - two conflicting default heads are never both held;
//! - adding an outranking pair never turns a held atom undecided, at each
//!   stage whose candidates, and the overturn conditions that match them,
//!   the pair leaves as they were (reading 17);
//! - every held atom has a why, which names the held candidates the trace
//!   gives it.
//!
//! The checks read a run's trace and the set's declared conflicts, and
//! test whether two atoms conflict with code of their own, so a fault in
//! the engine's own test cannot hide itself here.

// Reads the vector file from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::PathBuf;

use pneuma_rules::{
    check, compile, parse_toml, run, Atom, Candidate, Compiled, Conflict, ConflictForm, Fate, Lint,
    RuleKind, Stage, Trace, Why,
};
use proptest::prelude::*;
use serde_json::Value;

// ---------------------------------------------------------------------------
// The three checks, on one set and its facts.

/// A ground atom's key under one side of a conflict, or `None` when the
/// atom is not that side's predicate (contract, section 4.2).
fn key<'a>(atom: &'a Atom, predicate: &str, positions: &[u64]) -> Option<Vec<&'a String>> {
    if atom.predicate() != predicate {
        return None;
    }
    positions
        .iter()
        .map(|&k| atom.args().get(usize::try_from(k).ok()?))
        .collect()
}

/// Whether two keys are one key: both there, and equal.
fn same(p: Option<Vec<&String>>, q: Option<Vec<&String>>) -> bool {
    p.is_some() && p == q
}

/// Whether two ground atoms conflict under a conflict, as section 4.2 says,
/// written apart from the engine's own test.
fn conflict(k: &Conflict, x: &Atom, y: &Atom) -> bool {
    match &k.form {
        ConflictForm::Functional { predicate, key: at } => {
            x != y && same(key(x, predicate, at), key(y, predicate, at))
        }
        ConflictForm::Pair { a, b, key_a, key_b } => {
            same(key(x, a, key_a), key(y, b, key_b)) || same(key(y, a, key_a), key(x, b, key_b))
        }
    }
}

/// Every head a trace holds.
fn held(trace: &Trace) -> BTreeSet<Atom> {
    trace
        .stages
        .iter()
        .flat_map(|st| st.held.iter().cloned())
        .collect()
}

/// The heads a trace holds that some held default candidate gives.
fn held_by_default(trace: &Trace) -> BTreeSet<Atom> {
    trace
        .stages
        .iter()
        .flat_map(|st| &st.candidates)
        .filter(|c| c.fate == Fate::Held && c.kind == RuleKind::Default)
        .map(|c| c.head.clone())
        .collect()
}

/// Property 1: no two held default heads conflict. Nor does any other pair
/// of held heads: two fixed heads that conflict are the error
/// `fixed-conflict`, and a fixed head blocks a default one it conflicts
/// with, so a run holds no conflicting pair at all.
fn no_conflicting_heads_held(c: &Compiled, trace: &Trace) -> Result<(), String> {
    let held: Vec<Atom> = held(trace).into_iter().collect();
    let defaults = held_by_default(trace);
    for (i, x) in held.iter().enumerate() {
        for y in &held[i + 1..] {
            if let Some(k) = c.conflicts().iter().find(|k| conflict(k, x, y)) {
                let both = defaults.contains(x) && defaults.contains(y);
                return Err(format!(
                    "{x} and {y} both held, conflicting under {}{}",
                    k.id,
                    if both { ", both default heads" } else { "" }
                ));
            }
        }
    }
    Ok(())
}

/// Property 3: every held atom has a why, at the stage that holds it,
/// naming exactly the held candidates the trace gives that head.
fn every_held_atom_has_a_why(
    trace: &Trace,
    why: impl Fn(&Atom) -> Option<Why>,
) -> Result<(), String> {
    for st in &trace.stages {
        for h in &st.held {
            let support: Vec<Candidate> = st
                .candidates
                .iter()
                .filter(|c| c.head == *h && c.fate == Fate::Held)
                .cloned()
                .collect();
            if support.is_empty() {
                return Err(format!("{h} is held at stage {} by no candidate", st.stage));
            }
            match why(h) {
                Some(Why::Held { stage, by }) if stage == st.stage && by == support => {}
                other => return Err(format!("why {h}: {other:?}, not its {support:?}")),
            }
        }
    }
    Ok(())
}

/// The text with one more outranking pair, `higher` over `lower`.
fn with_pair(text: &str, higher: &str, lower: &str) -> String {
    let pair = format!("{{ higher = '{higher}', lower = '{lower}' }}");
    let mut out = String::new();
    let mut added = false;
    for line in text.lines() {
        writeln!(out, "{line}").unwrap();
        if line == "outranks = [" {
            writeln!(out, "  {pair},").unwrap();
            added = true;
        }
    }
    if !added {
        writeln!(out, "outranks = [{pair}]").unwrap();
    }
    out
}

/// What a stage's held test reads (section 4.2): its candidates, and which
/// of them overturn conditions match. Outranking decides the rest.
fn reading(st: &Stage) -> Vec<(&str, &Atom, &[Atom], bool)> {
    st.candidates
        .iter()
        .map(|c| {
            let overturned = c.fate == Fate::Overturned;
            (c.rule.as_str(), &c.head, c.body.as_slice(), overturned)
        })
        .collect()
}

/// What property 2 met: the pairs added and run, and the held atoms it
/// compared at stages that read as they did.
#[derive(Default)]
struct Tried {
    pairs: usize,
    compared: usize,
}

/// Property 2 for one added pair: every atom held at a stage of `before`
/// whose reading `after` leaves unchanged is held there in `after`, and so
/// not undecided.
fn keeps_what_was_held(before: &Trace, after: &Trace, tried: &mut Tried) -> Result<(), String> {
    for (old, new) in before.stages.iter().zip(&after.stages) {
        if reading(old) != reading(new) {
            continue;
        }
        for h in &old.held {
            tried.compared += 1;
            let undecided = new
                .candidates
                .iter()
                .any(|x| x.head == *h && x.fate == Fate::Undecided);
            if undecided {
                return Err(format!("{h}, held at stage {}, turns undecided", old.stage));
            }
            if !new.held.contains(h) {
                return Err(format!(
                    "{h}, held at stage {}, is no longer held",
                    old.stage
                ));
            }
        }
    }
    Ok(())
}

/// Property 2 over every pair of the set's rules that the set does not hold
/// already: the set with that pair added, when the checker accepts it and
/// its run concludes, keeps what the run before it held.
fn adding_a_pair_keeps_what_was_held(
    text: &str,
    c: &Compiled,
    facts: &[Atom],
    before: &Trace,
    tried: &mut Tried,
) -> Result<(), String> {
    let ids: Vec<&String> = c.rules().keys().collect();
    for higher in &ids {
        for lower in &ids {
            if higher == lower {
                continue;
            }
            let rs = parse_toml(&with_pair(text, higher, lower)).unwrap();
            let after = match compile(rs) {
                Ok(after) => after,
                Err(findings) => {
                    // A pair already declared, or one that closes a cycle.
                    let only = [Lint::DuplicateId, Lint::OutrankingCycle];
                    if findings.iter().all(|f| only.contains(&f.lint)) {
                        continue;
                    }
                    return Err(format!("{higher} > {lower}: {findings:?}"));
                }
            };
            let mut more = after.facts();
            for fact in facts {
                more.insert(fact.clone()).unwrap();
            }
            let Ok(r) = run(&more) else {
                continue;
            };
            tried.pairs += 1;
            keeps_what_was_held(before, r.trace(), tried)
                .map_err(|e| format!("with {higher} over {lower}: {e}"))?;
        }
    }
    Ok(())
}

/// All three properties on one set and its facts; `Ok(false)` when the set's
/// run does not conclude, so there is nothing to check.
fn properties(text: &str, facts: &[Atom], tried: &mut Tried) -> Result<bool, String> {
    let c = compile(parse_toml(text).map_err(|e| e.to_string())?)
        .map_err(|f| format!("refused: {f:?}"))?;
    let mut given = c.facts();
    for fact in facts {
        given.insert(fact.clone()).map_err(|e| e.to_string())?;
    }
    let Ok(r) = run(&given) else {
        return Ok(false);
    };
    if r.held() != held(r.trace()) {
        return Err("the run's held atoms are not its stages' held atoms".into());
    }
    no_conflicting_heads_held(&c, r.trace())?;
    every_held_atom_has_a_why(r.trace(), |a| r.why(a))?;
    adding_a_pair_keeps_what_was_held(text, &c, facts, r.trace(), tried)?;
    Ok(true)
}

// ---------------------------------------------------------------------------
// Small rule sets for proptest to draw.

/// Given predicates' atoms, which any rule may read: `a`, `b` and `n` over a
/// thing, `c` over a thing and a choice, `n`'s count compared.
const GIVEN: [&[&str]; 9] = [
    &["a", "?t"],
    &["a", "?u"],
    &["b", "?t"],
    &["a", "t1"],
    &["b", "t2"],
    &["c", "?t", "?k"],
    &["c", "?t", "one"],
    &["c", "?u", "?k"],
    &["n", "?t", "?v"],
];

/// The first level's atoms and built-ins, which rules of the second level
/// read.
const FIRST: [&[&str]; 7] = [
    &["x", "?t", "?k"],
    &["y", "?t", "?k"],
    &["x", "?t", "one"],
    &["y", "?u", "two"],
    &["x", "?u", "?k"],
    &["undecided:cx", "?t"],
    &["undecided:cxy", "?t"],
];

/// The derived predicates and their levels: `x` and `y` read given
/// predicates; `z` and `w` read those and the first level.
const DERIVED: [(&str, u8); 4] = [("x", 1), ("y", 1), ("z", 2), ("w", 2)];

/// The conflicts a set may declare: `x` by its thing, `x` against `y`, `z`
/// by its thing, and `z` against `w`.
const CONFLICTS: [(&str, &str); 4] = [
    ("cx", "predicate = 'x', key = [0]"),
    ("cxy", "a = 'x', b = 'y', key_a = [0], key_b = [0]"),
    ("cz", "predicate = 'z', key = [0]"),
    ("czw", "a = 'z', b = 'w', key_a = [0], key_b = [0]"),
];

#[derive(Clone, Debug)]
struct RuleDraw {
    fixed: bool,
    head: usize,
    body: Vec<usize>,
    test: u8,
    head_t: u8,
    head_k: u8,
}

#[derive(Clone, Debug)]
struct OverturnDraw {
    targets: Vec<usize>,
    body: usize,
}

#[derive(Clone, Debug)]
struct SetDraw {
    rules: Vec<RuleDraw>,
    overturns: Vec<OverturnDraw>,
    conflicts: Vec<bool>,
    may_be_undecided: Vec<bool>,
    order: Vec<usize>,
    pairs: Vec<bool>,
    min_n: u8,
    cap: u8,
    facts: Vec<(u8, u8, u8, u8)>,
}

fn quoted(atom: &[String]) -> String {
    let parts: Vec<String> = atom.iter().map(|p| format!("'{p}'")).collect();
    format!("[{}]", parts.join(", "))
}

impl SetDraw {
    /// Rule `i`'s head predicate and its level. The first four rules
    /// conclude `x`, `y`, `z` and `w` in turn, so every derived predicate a
    /// body reads has a rule.
    fn head(&self, i: usize) -> (&'static str, u8) {
        DERIVED[if i < DERIVED.len() {
            i
        } else {
            self.rules[i].head % DERIVED.len()
        }]
    }

    /// The atoms a rule or overturn condition of a level may read: given
    /// atoms, then the first level's, without a built-in of a conflict the
    /// set does not declare.
    fn menu(&self, level: u8) -> Vec<&'static [&'static str]> {
        let mut out: Vec<&[&str]> = GIVEN.to_vec();
        if level > 1 {
            for atom in FIRST {
                let declared = |id: &str| {
                    CONFLICTS
                        .iter()
                        .zip(&self.conflicts)
                        .any(|((k, _), on)| *on && *k == id)
                };
                match atom[0].strip_prefix("undecided:") {
                    Some(id) if !declared(id) => {}
                    _ => out.push(atom),
                }
            }
        }
        out
    }

    fn rule_line(&self, i: usize) -> String {
        let r = &self.rules[i];
        let (head, level) = self.head(i);
        let menu = self.menu(level);
        let mut body: Vec<Vec<String>> = Vec::new();
        for &b in &r.body {
            let atom: Vec<String> = menu[b % menu.len()].iter().map(|s| s.to_string()).collect();
            if !body.contains(&atom) {
                body.push(atom);
            }
        }
        let bound: BTreeSet<String> = body
            .iter()
            .flatten()
            .filter(|p| p.starts_with('?'))
            .cloned()
            .collect();
        if bound.contains("?v") {
            match r.test {
                1 => body.push(vec!["at-least".into(), "?v".into(), "min_n".into()]),
                2 => body.push(vec!["below".into(), "?v".into(), "cap".into()]),
                _ => {}
            }
        }
        let var_or = |var: &str, constant: &str| {
            if bound.contains(var) {
                var.to_string()
            } else {
                constant.to_string()
            }
        };
        let thing = match r.head_t {
            0 => var_or("?t", "t1"),
            1 => var_or("?u", "t2"),
            _ => "t3".to_string(),
        };
        let mut head_atom = vec![head.to_string(), thing];
        if head != "w" {
            head_atom.push(match r.head_k {
                0 => var_or("?k", "one"),
                1 => "one".into(),
                _ => "two".into(),
            });
        }
        let body: Vec<String> = body.iter().map(|a| quoted(a)).collect();
        format!(
            "  {{ id = 'r{}', kind = '{}', head = {}, body = [{}] }},",
            i + 1,
            if r.fixed { "fixed" } else { "default" },
            quoted(&head_atom),
            body.join(", ")
        )
    }

    fn render(&self) -> String {
        let mut t = String::new();
        writeln!(t, "id = 'pneuma-rules-props/0'").unwrap();
        writeln!(t, "engine = 'pneuma-reason/0'").unwrap();
        writeln!(
            t,
            "enums = {{ thing = ['t1', 't2', 't3'], choice = ['one', 'two'] }}"
        )
        .unwrap();
        writeln!(
            t,
            "params = {{ min_n = {}, cap = '{}' }}",
            self.min_n, self.cap
        )
        .unwrap();
        writeln!(
            t,
            "limits = {{ max_facts = 100, max_candidates = 5000, max_held = 5000 }}"
        )
        .unwrap();
        writeln!(t, "predicate = [").unwrap();
        for p in [
            "{ name = 'a', args = ['enum:thing'], origin = 'checked' }",
            "{ name = 'b', args = ['enum:thing'], origin = 'inferred' }",
            "{ name = 'c', args = ['enum:thing', 'enum:choice'], origin = 'checked' }",
            "{ name = 'n', args = ['enum:thing', 'count'], origin = 'checked' }",
            "{ name = 'x', args = ['enum:thing', 'enum:choice'], origin = 'derived' }",
            "{ name = 'y', args = ['enum:thing', 'enum:choice'], origin = 'derived' }",
            "{ name = 'z', args = ['enum:thing', 'enum:choice'], origin = 'derived' }",
            "{ name = 'w', args = ['enum:thing'], origin = 'derived' }",
        ] {
            writeln!(t, "  {p},").unwrap();
        }
        writeln!(t, "]").unwrap();
        writeln!(t, "rule = [").unwrap();
        for i in 0..self.rules.len() {
            writeln!(t, "{}", self.rule_line(i)).unwrap();
        }
        writeln!(t, "]").unwrap();
        // Overturn conditions target default rules only, and read below the
        // lowest level they target, so they make no loop.
        let mut overturns = Vec::new();
        for (j, o) in self.overturns.iter().enumerate() {
            let mut targets: Vec<usize> = Vec::new();
            for &x in &o.targets {
                let x = x % self.rules.len();
                if !self.rules[x].fixed && !targets.contains(&x) {
                    targets.push(x);
                }
            }
            let Some(level) = targets.iter().map(|&x| self.head(x).1).min() else {
                continue;
            };
            let menu = self.menu(level);
            let atom: Vec<String> = menu[o.body % menu.len()]
                .iter()
                .map(|s| s.to_string())
                .collect();
            let ids: Vec<String> = targets.iter().map(|x| format!("'r{}'", x + 1)).collect();
            overturns.push(format!(
                "  {{ id = 'o{}', targets = [{}], body = [{}] }},",
                j + 1,
                ids.join(", "),
                quoted(&atom)
            ));
        }
        if !overturns.is_empty() {
            writeln!(t, "overturn = [\n{}\n]", overturns.join("\n")).unwrap();
        }
        let conflicts: Vec<String> = CONFLICTS
            .iter()
            .zip(&self.conflicts)
            .zip(&self.may_be_undecided)
            .filter(|((_, on), _)| **on)
            .map(|(((id, form), _), open)| {
                format!("  {{ id = '{id}', {form}, may_be_undecided = {open} }},")
            })
            .collect();
        if !conflicts.is_empty() {
            writeln!(t, "conflict = [\n{}\n]", conflicts.join("\n")).unwrap();
        }
        // Pairs along one order of the rules, so none closes a cycle.
        let order: Vec<usize> = self
            .order
            .iter()
            .copied()
            .filter(|&x| x < self.rules.len())
            .collect();
        let mut pairs = Vec::new();
        let mut bit = self.pairs.iter();
        for (i, &h) in order.iter().enumerate() {
            for &l in &order[i + 1..] {
                if bit.next().copied().unwrap_or(false) {
                    pairs.push(format!(
                        "  {{ higher = 'r{}', lower = 'r{}' }},",
                        h + 1,
                        l + 1
                    ));
                }
            }
        }
        writeln!(t, "outranks = [").unwrap();
        for p in pairs {
            writeln!(t, "{p}").unwrap();
        }
        writeln!(t, "]").unwrap();
        t
    }

    /// The text, with every conflict the checker finds unranked marked
    /// `may_be_undecided`, as `random.json`'s sets are (reading 19).
    fn accepted(&self) -> String {
        let mut draw = self.clone();
        let text = draw.render();
        let rs = parse_toml(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
        let mut other = Vec::new();
        for f in check(&rs) {
            let part = f.part.to_string();
            match (f.lint, part.strip_prefix("conflict:")) {
                (Lint::UnrankedConflict, Some(id)) => {
                    let at = CONFLICTS.iter().position(|(k, _)| *k == id).unwrap();
                    draw.may_be_undecided[at] = true;
                }
                _ => other.push(f),
            }
        }
        assert!(other.is_empty(), "the draw makes {other:?}\n{text}");
        draw.render()
    }

    fn facts(&self) -> Vec<Atom> {
        let thing = |t: u8| format!("t{}", t % 3 + 1);
        let choice = |k: u8| if k == 0 { "one" } else { "two" }.to_string();
        self.facts
            .iter()
            .map(|&(p, t, k, v)| match p % 4 {
                0 => Atom::new(["a".to_string(), thing(t)]),
                1 => Atom::new(["b".to_string(), thing(t)]),
                2 => Atom::new(["c".to_string(), thing(t), choice(k)]),
                _ => Atom::new(["n".to_string(), thing(t), (v % 4).to_string()]),
            })
            .collect()
    }
}

fn rule_draw() -> impl Strategy<Value = RuleDraw> {
    (
        0u8..7,
        0usize..4,
        proptest::collection::vec(0usize..16, 1..=3),
        0u8..3,
        0u8..3,
        0u8..3,
    )
        .prop_map(|(kind, head, body, test, head_t, head_k)| RuleDraw {
            fixed: kind == 0,
            head,
            body,
            test,
            head_t,
            head_k,
        })
}

fn set_draw() -> impl Strategy<Value = SetDraw> {
    (
        proptest::collection::vec(rule_draw(), 4..=8),
        proptest::collection::vec(
            (proptest::collection::vec(0usize..8, 1..=2), 0usize..16)
                .prop_map(|(targets, body)| OverturnDraw { targets, body }),
            0..=3,
        ),
        proptest::collection::vec((0u8..4).prop_map(|b| b > 0), 4),
        proptest::collection::vec(any::<bool>(), 4),
        Just((0..8).collect::<Vec<usize>>()).prop_shuffle(),
        proptest::collection::vec((0u8..4).prop_map(|b| b == 0), 28),
        (0u8..4, 0u8..4),
        proptest::collection::vec((0u8..4, 0u8..3, 0u8..2, 0u8..4), 2..=10),
    )
        .prop_map(
            |(rules, overturns, conflicts, may_be_undecided, order, pairs, (min_n, cap), facts)| {
                SetDraw {
                    rules,
                    overturns,
                    conflicts,
                    may_be_undecided,
                    order,
                    pairs,
                    min_n,
                    cap,
                    facts,
                }
            },
        )
}

/// Drawn sets per run: 1,024 in the release build that CI runs, 32 in the
/// unoptimised build that cargo-mutants runs (reading 34).
const CASES: u32 = if cfg!(debug_assertions) { 32 } else { 1024 };

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn drawn_sets_hold_the_properties_the_pair_property_narrowed(draw in set_draw()) {
        let text = draw.accepted();
        let mut tried = Tried::default();
        let result = properties(&text, &draw.facts(), &mut tried);
        prop_assert!(result.is_ok(), "{}\n{text}", result.unwrap_err());
    }
}

// ---------------------------------------------------------------------------
// The same properties over every set of random.json.

/// R1's cases: each set's text and facts.
fn random_sets() -> Vec<(String, String, Vec<Atom>)> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spikes/vectors/reason/random.json");
    let value: Value =
        serde_json::from_slice(&std::fs::read(path).expect("random.json")).expect("vector JSON");
    value["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| {
            let text: String = case["input"]["rules"]
                .as_array()
                .unwrap()
                .iter()
                .map(|l| format!("{}\n", l.as_str().unwrap()))
                .collect();
            let facts = case["input"]["facts"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| Atom::new(serde_json::from_value::<Vec<String>>(a.clone()).unwrap()))
                .collect();
            (case["name"].as_str().unwrap().to_string(), text, facts)
        })
        .collect()
}

/// Every set in the release build; every sixteenth in the unoptimised one,
/// which cargo-mutants runs.
const EVERY: usize = if cfg!(debug_assertions) { 16 } else { 1 };

#[test]
fn every_random_set_holds_the_properties_the_pair_property_narrowed() {
    let mut runs = 0;
    let mut tried = Tried::default();
    for (name, text, facts) in random_sets().into_iter().step_by(EVERY) {
        match properties(&text, &facts, &mut tried) {
            Ok(true) => runs += 1,
            Ok(false) => {}
            Err(e) => panic!("{name}: {e}"),
        }
    }
    // 1,851 of the 2,000 runs conclude.
    assert!(runs * EVERY > 1700, "{runs} runs");
    assert!(
        tried.pairs > runs && tried.compared > tried.pairs,
        "{} pairs, {} atoms",
        tried.pairs,
        tried.compared
    );
}

// ---------------------------------------------------------------------------
// Where property 2 stops: reading 17's two kinds of stage.

/// A set in which `x` and `y`, unranked, are undecided at stage 1, and
/// `q(yes)` and `q(no)` conflict, unranked, at the stage after what their
/// rules and overturn conditions read, which the caller gives. Adding `rx`
/// over `ry` holds `x`.
fn x_and_y_then_q(rules: &str, overturns: &str) -> String {
    format!(
        "id = 'pneuma-rules-pair/0'
engine = 'pneuma-reason/0'
enums = {{ thing = ['t1'], answer = ['yes', 'no'] }}
limits = {{ max_facts = 100, max_candidates = 100, max_held = 100 }}
predicate = [
  {{ name = 'a', args = ['enum:thing'], origin = 'checked' }},
  {{ name = 'b', args = ['enum:thing'], origin = 'checked' }},
  {{ name = 'f', args = ['enum:thing'], origin = 'checked' }},
  {{ name = 'x', args = ['enum:thing'], origin = 'derived' }},
  {{ name = 'y', args = ['enum:thing'], origin = 'derived' }},
  {{ name = 'q', args = ['enum:thing', 'enum:answer'], origin = 'derived' }},
]
rule = [
  {{ id = 'rx', kind = 'default', head = ['x', '?t'], body = [['a', '?t']] }},
  {{ id = 'ry', kind = 'default', head = ['y', '?t'], body = [['b', '?t']] }},
{rules}]
{overturns}conflict = [
  {{ id = 'xy', a = 'x', b = 'y', key_a = [0], key_b = [0], may_be_undecided = true }},
  {{ id = 'qc', predicate = 'q', key = [0], may_be_undecided = true }},
]
"
    )
}

/// The stage-2 trace entry and the held atoms of a set's run on `a`, `b`
/// and `f` of `t1`, for a set whose `q` reads stage 1.
fn second_stage(text: &str) -> (Stage, BTreeSet<Atom>) {
    let c = compile(parse_toml(text).unwrap()).unwrap();
    let mut facts = c.facts();
    for p in ["a", "b", "f"] {
        facts.insert(Atom::new([p, "t1"])).unwrap();
    }
    let r = run(&facts).unwrap();
    (r.trace().stages[1].clone(), r.held())
}

#[test]
fn a_pair_can_turn_a_held_atom_undecided_where_a_stage_reads_otherwise() {
    let q = |a: &str| Atom::new(["q", "t1", a]);
    let fates = |st: &Stage| -> BTreeMap<String, Fate> {
        st.candidates
            .iter()
            .map(|c| (c.rule.clone(), c.fate))
            .collect()
    };
    let fate = |pairs: &[(&str, Fate)]| -> BTreeMap<String, Fate> {
        pairs.iter().map(|(r, f)| (r.to_string(), *f)).collect()
    };

    // Reading 17's example: the pair holds x, which gives q(yes) a
    // candidate at stage 2, unranked against q(no), which was held.
    let text = x_and_y_then_q(
        "  { id = 'q_yes', kind = 'default', head = ['q', '?t', 'yes'], body = [['x', '?t']] },
  { id = 'q_no', kind = 'default', head = ['q', '?t', 'no'], body = [['f', '?t']] },
",
        "",
    );
    let (before, held) = second_stage(&text);
    let (after, held_after) = second_stage(&with_pair(&text, "rx", "ry"));
    assert!(held.contains(&q("no")) && !held_after.contains(&q("no")));
    assert_eq!(fates(&before), fate(&[("q_no", Fate::Held)]));
    assert_eq!(
        fates(&after),
        fate(&[("q_no", Fate::Undecided), ("q_yes", Fate::Undecided)])
    );
    assert_ne!(
        reading(&before).len(),
        reading(&after).len(),
        "new candidates"
    );

    // The same candidates, read otherwise: an overturn condition on q(no)
    // reads x and y's undecided key, which the pair removes. q(no) then
    // survives, unranked against q(yes), which was held.
    let text = x_and_y_then_q(
        "  { id = 'q_yes', kind = 'default', head = ['q', '?t', 'yes'], body = [['f', '?t']] },
  { id = 'q_no', kind = 'default', head = ['q', '?t', 'no'], body = [['f', '?t']] },
",
        "overturn = [
  { id = 'o1', targets = ['q_no'], body = [['undecided:xy', '?t']] },
]
",
    );
    let (before, held) = second_stage(&text);
    let (after, held_after) = second_stage(&with_pair(&text, "rx", "ry"));
    assert!(held.contains(&q("yes")) && !held_after.contains(&q("yes")));
    assert_eq!(
        fates(&before),
        fate(&[("q_no", Fate::Overturned), ("q_yes", Fate::Held)])
    );
    assert_eq!(
        fates(&after),
        fate(&[("q_no", Fate::Undecided), ("q_yes", Fate::Undecided)])
    );
    let candidates = |st: &Stage| -> Vec<(String, Atom, Vec<Atom>)> {
        st.candidates
            .iter()
            .map(|c| (c.rule.clone(), c.head.clone(), c.body.clone()))
            .collect()
    };
    assert_eq!(
        candidates(&before),
        candidates(&after),
        "the same candidates"
    );
    assert_ne!(reading(&before), reading(&after), "read otherwise");
}

#[test]
fn the_checks_find_what_they_look_for() {
    // Each check, handed a trace that breaks its property, says so: a trace
    // edited to hold both of two conflicting heads, one whose held head has
    // another support than why gives, and a pair's run in which a held head
    // turns undecided at a stage that reads as it did.
    let text = x_and_y_then_q(
        "  { id = 'q_yes', kind = 'default', head = ['q', '?t', 'yes'], body = [['f', '?t']] },
  { id = 'q_no', kind = 'default', head = ['q', '?t', 'no'], body = [['f', '?t']] },
",
        "",
    );
    let c = compile(parse_toml(&with_pair(&text, "q_yes", "q_no")).unwrap()).unwrap();
    let mut facts = c.facts();
    for p in ["a", "b", "f"] {
        facts.insert(Atom::new([p, "t1"])).unwrap();
    }
    let r = run(&facts).unwrap();
    let (yes, no) = (Atom::new(["q", "t1", "yes"]), Atom::new(["q", "t1", "no"]));
    // q reads only facts here, so it shares stage 1 with x and y.
    let at = r
        .trace()
        .stages
        .iter()
        .position(|st| st.held.contains(&yes))
        .unwrap();
    assert!(no_conflicting_heads_held(&c, r.trace()).is_ok());
    assert!(every_held_atom_has_a_why(r.trace(), |a| r.why(a)).is_ok());
    let mut tried = Tried::default();
    assert!(keeps_what_was_held(r.trace(), r.trace(), &mut tried).is_ok());
    assert_eq!(tried.compared, 1, "q(yes) compared with itself");

    // Both q heads held, the outranked one's candidate made held.
    let mut both = r.trace().clone();
    both.stages[at].held.push(no.clone());
    both.stages[at].held.sort();
    for cand in &mut both.stages[at].candidates {
        cand.fate = Fate::Held;
        cand.by.clear();
    }
    let err = no_conflicting_heads_held(&c, &both).unwrap_err();
    assert!(err.contains("both default heads"), "{err}");
    // why still reads the run's own trace, which holds q(no) not at all.
    let err = every_held_atom_has_a_why(&both, |a| r.why(a)).unwrap_err();
    assert!(err.starts_with(&format!("why {no}: None")), "{err}");
    // A held head with no held candidate.
    let mut bare = r.trace().clone();
    bare.stages[at].candidates.retain(|cand| cand.head != yes);
    let err = every_held_atom_has_a_why(&bare, |a| r.why(a)).unwrap_err();
    assert!(err.contains("by no candidate"), "{err}");

    // q(yes) undecided, and then outranked, in the run after a pair.
    let mut undecided = r.trace().clone();
    undecided.stages[at].held.clear();
    for cand in &mut undecided.stages[at].candidates {
        cand.fate = Fate::Undecided;
    }
    let err = keeps_what_was_held(r.trace(), &undecided, &mut tried).unwrap_err();
    assert!(err.contains("turns undecided"), "{err}");
    let mut outranked = undecided.clone();
    for cand in &mut outranked.stages[at].candidates {
        cand.fate = Fate::Outranked;
    }
    let err = keeps_what_was_held(r.trace(), &outranked, &mut tried).unwrap_err();
    assert!(err.contains("no longer held"), "{err}");

    let qc = c.conflicts().iter().find(|k| k.id == "qc").unwrap();
    let xy = c.conflicts().iter().find(|k| k.id == "xy").unwrap();
    assert!(conflict(qc, &yes, &no) && !conflict(qc, &yes, &yes));
    assert!(!conflict(qc, &yes, &Atom::new(["q", "t2", "no"])));
    assert!(conflict(
        xy,
        &Atom::new(["y", "t1"]),
        &Atom::new(["x", "t1"])
    ));
    assert!(!conflict(
        xy,
        &Atom::new(["x", "t1"]),
        &Atom::new(["x", "t2"])
    ));
    assert!(!conflict(
        xy,
        &Atom::new(["y", "t1"]),
        &Atom::new(["x", "t2"])
    ));
    assert_eq!(
        with_pair("outranks = [\n]\n", "r1", "r2"),
        "outranks = [\n  { higher = 'r1', lower = 'r2' },\n]\n"
    );
    assert_eq!(
        with_pair("rule = []\n", "r1", "r2"),
        "rule = []\noutranks = [{ higher = 'r1', lower = 'r2' }]\n"
    );
}
