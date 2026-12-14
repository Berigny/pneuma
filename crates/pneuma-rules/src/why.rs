//! Why and why not (`docs/contracts/reason.md`, section 5): views of a
//! run. Both functions below take the facts and the trace, never the run's
//! own work, so an answer can only say what the trace says (foundation
//! section 3.3); why not also reads the set's rules, stages and parameters,
//! to name what a rule that has no candidate is missing. Each names the
//! step of the Python reference (`tools/ref/reason.py`) it matches.

use std::collections::BTreeSet;

use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

use crate::compile::Compiled;
use crate::run::{
    add_readable, instantiate, matches, ready, test, Binding, Candidate, Fate, Readable, Seen,
    Stage, Trace,
};
use crate::set::Atom;
use crate::syntax::is_var;

/// Why an atom holds (section 5.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// It is a fact.
    Given,
    /// A stage holds it.
    Held {
        /// The stage.
        stage: u32,
        /// Each held candidate with that head, in the trace's order.
        by: Vec<Candidate>,
    },
    /// It is the built-in atom of a key a stage left undecided.
    Undecided {
        /// The stage.
        stage: u32,
        /// The record's undecided heads.
        heads: Vec<Atom>,
        /// The record's rules.
        rules: Vec<String>,
    },
}

/// Why a rule does not conclude a head (section 5.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WhyNot {
    /// The set has no such rule.
    NoSuchRule,
    /// The head is not ground, or no binding of the rule's head gives it.
    HeadMismatch,
    /// A candidate of the rule with that head is held.
    Held,
    /// The rule has candidates with that head and none is held.
    Refused {
        /// Each of them, in the trace's order.
        candidates: Vec<Candidate>,
    },
    /// No candidate, and some body atom, under the head's binding, matches
    /// nothing readable at the rule's stage.
    Missing {
        /// Those atoms, sorted; a variable the head does not bind stays.
        atoms: Vec<Atom>,
    },
    /// No candidate, and each body atom matches on its own.
    NoJointMatch,
}

impl WhyNot {
    /// Every reason, in the contract's order.
    pub const ALL: [&'static str; 6] = [
        "no-such-rule",
        "head-mismatch",
        "held",
        "refused",
        "missing",
        "no-joint-match",
    ];

    /// The reason's code.
    pub fn code(&self) -> &'static str {
        match self {
            WhyNot::NoSuchRule => "no-such-rule",
            WhyNot::HeadMismatch => "head-mismatch",
            WhyNot::Held => "held",
            WhyNot::Refused { .. } => "refused",
            WhyNot::Missing { .. } => "missing",
            WhyNot::NoJointMatch => "no-joint-match",
        }
    }
}

/// A held candidate as why writes it: `{rule, kind, body}`.
struct Support<'a>(&'a Candidate);

impl Serialize for Support<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(3))?;
        map.serialize_entry("rule", &self.0.rule)?;
        map.serialize_entry("kind", &self.0.kind)?;
        map.serialize_entry("body", &self.0.body)?;
        map.end()
    }
}

/// The record of an undecided key as why writes it: `{heads, rules}`.
struct Record<'a> {
    heads: &'a [Atom],
    rules: &'a [String],
}

impl Serialize for Record<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(2))?;
        map.serialize_entry("heads", self.heads)?;
        map.serialize_entry("rules", self.rules)?;
        map.end()
    }
}

impl Serialize for Why {
    /// `{given: true}`, `{stage, by}` or `{stage, undecided: {heads,
    /// rules}}` (section 5.1).
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        match self {
            Why::Given => map.serialize_entry("given", &true)?,
            Why::Held { stage, by } => {
                map.serialize_entry("stage", stage)?;
                let by: Vec<Support<'_>> = by.iter().map(Support).collect();
                map.serialize_entry("by", &by)?;
            }
            Why::Undecided {
                stage,
                heads,
                rules,
            } => {
                map.serialize_entry("stage", stage)?;
                map.serialize_entry("undecided", &Record { heads, rules })?;
            }
        }
        map.end()
    }
}

impl Serialize for WhyNot {
    /// `{reason}`, with `candidates` for `refused` and `missing` for
    /// `missing` (section 5.2).
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("reason", self.code())?;
        match self {
            WhyNot::Refused { candidates } => {
                let refusals: Vec<_> = candidates.iter().map(Candidate::refusal).collect();
                map.serialize_entry("candidates", &refusals)?;
            }
            WhyNot::Missing { atoms } => map.serialize_entry("missing", atoms)?,
            _ => {}
        }
        map.end()
    }
}

/// Why an atom holds, from the facts and the trace alone (`why`).
pub(crate) fn why(facts: &BTreeSet<Atom>, trace: &Trace, atom: &Atom) -> Option<Why> {
    if facts.contains(atom) {
        return Some(Why::Given);
    }
    for st in &trace.stages {
        if st.held.contains(atom) {
            let by = st
                .candidates
                .iter()
                .filter(|c| c.head == *atom && c.fate == Fate::Held)
                .cloned()
                .collect();
            return Some(Why::Held {
                stage: st.stage,
                by,
            });
        }
        if let Some(rec) = st.undecided.iter().find(|rec| rec.atom() == *atom) {
            return Some(Why::Undecided {
                stage: st.stage,
                heads: rec.heads.clone(),
                rules: rec.rules.clone(),
            });
        }
    }
    None
}

/// The binding that turns a head pattern into a ground head, or `None`
/// when the head is not ground or no binding gives it (`_unify`).
fn unify(pattern: &Atom, head: &Atom) -> Option<Binding> {
    if pattern.parts().len() != head.parts().len()
        || pattern.predicate() != head.predicate()
        || head.parts().iter().any(|a| is_var(a))
    {
        return None;
    }
    let mut b = Binding::new();
    for (p, v) in pattern.args().iter().zip(head.args()) {
        if !is_var(p) {
            if p != v {
                return None;
            }
        } else if let Some(bound) = b.get(p) {
            if bound != v {
                return None;
            }
        } else {
            b.insert(p.clone(), v.clone());
        }
    }
    Some(b)
}

/// Why a rule does not conclude a head, from the set, the facts and the
/// trace alone (`why_not`). The rule's candidates come from its stage's
/// trace entry; when it has none, each body atom is matched on its own
/// against the facts and what earlier stages of the trace held or left
/// undecided, so the answer never depends on the order atoms are tried.
pub(crate) fn why_not(
    c: &Compiled,
    facts: &BTreeSet<Atom>,
    trace: &Trace,
    rule_id: &str,
    head: &Atom,
) -> WhyNot {
    let Some(rule) = c.rules().get(rule_id) else {
        return WhyNot::NoSuchRule;
    };
    let Some(theta) = unify(&rule.head, head) else {
        return WhyNot::HeadMismatch;
    };
    let stage = c.stage(rule.head.predicate()).unwrap_or_default();
    let mine: Vec<&Candidate> = trace
        .stages
        .iter()
        .filter(|st| st.stage == stage)
        .flat_map(|st| &st.candidates)
        .filter(|cand| cand.rule == rule_id && cand.head == *head)
        .collect();
    if mine.iter().any(|cand| cand.fate == Fate::Held) {
        return WhyNot::Held;
    }
    if !mine.is_empty() {
        return WhyNot::Refused {
            candidates: mine.into_iter().cloned().collect(),
        };
    }
    // What the rule's stage reads: the facts, and the stages before it,
    // whose held heads and undecided keys its atoms match and whose trace
    // entries its status built-ins read.
    let earlier: Vec<&Stage> = trace.stages.iter().filter(|st| st.stage < stage).collect();
    let mut readable = Readable::new();
    add_readable(&mut readable, facts);
    for st in &earlier {
        add_readable(&mut readable, &st.held);
        let builtins: Vec<Atom> = st.undecided.iter().map(|rec| rec.atom()).collect();
        add_readable(&mut readable, &builtins);
    }
    let seen = Seen::new(earlier);
    let mut missing = BTreeSet::new();
    for atom in &rule.body {
        let absent = if atom.is_test() {
            ready(atom, &theta) && !test(c, atom, &theta, &seen)
        } else {
            matches(atom, &theta, &readable).is_empty()
        };
        if absent {
            missing.insert(instantiate(atom, &theta));
        }
    }
    if missing.is_empty() {
        WhyNot::NoJointMatch
    } else {
        WhyNot::Missing {
            atoms: missing.into_iter().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Stage;
    use crate::{compile, parse_toml, run};

    // X8's shape: a fixed rule blocks a default one, which an overturn
    // condition can overturn instead.
    const SET: &str = r#"id = "pneuma-rules-view/0"
engine = "pneuma-reason/0"
enums = { thing = ["t1", "t2"] }
limits = { max_facts = 10, max_candidates = 10, max_held = 10 }
predicate = [
  { name = "a", args = ["enum:thing"], origin = "checked" },
  { name = "b", args = ["enum:thing"], origin = "checked" },
  { name = "c", args = ["enum:thing"], origin = "checked" },
  { name = "x", args = ["enum:thing"], origin = "derived" },
  { name = "y", args = ["enum:thing"], origin = "derived" },
]
rule = [
  { id = "rf", kind = "fixed", head = ["x", "?t"], body = [["a", "?t"]] },
  { id = "rd", kind = "default", head = ["y", "?t"], body = [["b", "?t"]] },
]
overturn = [{ id = "o1", targets = ["rd"], body = [["c", "?t"]] }]
conflict = [{ id = "xy", a = "x", b = "y", key_a = [0], key_b = [0] }]
"#;

    fn atom(parts: &[&str]) -> Atom {
        Atom::new(parts.iter().copied())
    }

    #[test]
    fn why_and_why_not_follow_the_trace_they_are_given() {
        let c = compile(parse_toml(SET).unwrap()).unwrap();
        let mut facts = c.facts();
        facts.insert(atom(&["a", "t1"])).unwrap();
        facts.insert(atom(&["b", "t1"])).unwrap();
        let r = run(&facts).unwrap();
        let y = atom(&["y", "t1"]);
        let WhyNot::Refused { candidates } = r.why_not("rd", &y) else {
            panic!("rd is refused");
        };
        assert_eq!(
            (candidates[0].fate, candidates[0].by.clone()),
            (Fate::Blocked, vec!["rf".to_string()])
        );
        assert_eq!(r.why(&y), None);

        // The same run's trace, edited so that rd's candidate is held: why
        // and why not now say so, for nothing else is read.
        let mut trace = r.trace().clone();
        let cand = trace.stages[0]
            .candidates
            .iter_mut()
            .find(|cand| cand.rule == "rd")
            .unwrap();
        cand.fate = Fate::Held;
        cand.by.clear();
        trace.stages[0].held.push(y.clone());
        assert_eq!(why_not(&c, r.facts(), &trace, "rd", &y), WhyNot::Held);
        let Some(Why::Held { stage: 1, by }) = why(r.facts(), &trace, &y) else {
            panic!("y is held in the edited trace");
        };
        assert_eq!(by.len(), 1);
        assert_eq!(by[0].rule, "rd");

        // A trace whose stage has no candidate: each body atom is matched on
        // its own against the facts, and b(t1) is one.
        let empty = Trace {
            stages: vec![Stage {
                stage: 1,
                predicates: vec!["x".into(), "y".into()],
                candidates: Vec::new(),
                held: Vec::new(),
                undecided: Vec::new(),
            }],
        };
        assert_eq!(
            why_not(&c, r.facts(), &empty, "rd", &y),
            WhyNot::NoJointMatch
        );
        assert_eq!(
            why_not(&c, &BTreeSet::new(), &empty, "rd", &y),
            WhyNot::Missing {
                atoms: vec![atom(&["b", "t1"])]
            }
        );
        assert_eq!(why(&BTreeSet::new(), &empty, &atom(&["a", "t1"])), None);
        assert_eq!(
            why(r.facts(), &empty, &atom(&["a", "t1"])),
            Some(Why::Given)
        );
    }

    #[test]
    fn a_later_stage_reads_only_earlier_stages_of_the_trace() {
        // A set of two stages: q reads p. Why not q's rule, with no
        // candidate, finds p(t1) only when an earlier stage holds it.
        let set = r#"id = "pneuma-rules-later/0"
engine = "pneuma-reason/0"
enums = { thing = ["t1"] }
limits = { max_facts = 10, max_candidates = 10, max_held = 10 }
predicate = [
  { name = "a", args = ["enum:thing"], origin = "checked" },
  { name = "p", args = ["enum:thing"], origin = "derived" },
  { name = "q", args = ["enum:thing"], origin = "derived" },
]
rule = [
  { id = "rp", kind = "default", head = ["p", "?t"], body = [["a", "?t"]] },
  { id = "rq", kind = "default", head = ["q", "?t"], body = [["p", "?t"]] },
]
"#;
        let c = compile(parse_toml(set).unwrap()).unwrap();
        assert_eq!(
            (c.stage("a"), c.stage("p"), c.stage("q")),
            (Some(0), Some(1), Some(2))
        );
        let p = atom(&["p", "t1"]);
        let q = atom(&["q", "t1"]);
        let stage = |n: u32, held: Vec<Atom>| Stage {
            stage: n,
            predicates: Vec::new(),
            candidates: Vec::new(),
            held,
            undecided: Vec::new(),
        };
        let none = BTreeSet::new();
        let at = |stages: Vec<Stage>| why_not(&c, &none, &Trace { stages }, "rq", &q);
        assert_eq!(
            at(vec![stage(1, vec![p.clone()]), stage(2, Vec::new())]),
            WhyNot::NoJointMatch
        );
        let missing = WhyNot::Missing {
            atoms: vec![p.clone()],
        };
        assert_eq!(
            at(vec![stage(1, Vec::new()), stage(2, vec![p.clone()])]),
            missing
        );
        assert_eq!(
            at(vec![stage(1, Vec::new()), stage(2, Vec::new())]),
            missing
        );
    }

    #[test]
    fn why_not_refuses_heads_no_binding_gives() {
        let c = compile(parse_toml(SET).unwrap()).unwrap();
        let r = run(&c.facts()).unwrap();
        for head in [
            atom(&["y", "?t"]),
            atom(&["x", "t1"]),
            atom(&["y"]),
            atom(&["y", "t1", "t2"]),
            Atom::default(),
        ] {
            assert_eq!(r.why_not("rd", &head), WhyNot::HeadMismatch, "{head}");
        }
        assert_eq!(r.why_not("zz", &atom(&["y", "t1"])), WhyNot::NoSuchRule);
        assert_eq!(
            unify(&atom(&["p", "?t", "?t"]), &atom(&["p", "t1", "t2"])),
            None
        );
        assert_eq!(
            unify(&atom(&["p", "?t", "t2"]), &atom(&["p", "t1", "t1"])),
            None
        );
        let b = unify(&atom(&["p", "?t", "?t"]), &atom(&["p", "t1", "t1"])).unwrap();
        assert_eq!(b.get("?t").map(String::as_str), Some("t1"));
    }

    #[test]
    fn reasons_are_spelled_as_the_contract_writes_them() {
        let all = [
            WhyNot::NoSuchRule,
            WhyNot::HeadMismatch,
            WhyNot::Held,
            WhyNot::Refused {
                candidates: Vec::new(),
            },
            WhyNot::Missing { atoms: Vec::new() },
            WhyNot::NoJointMatch,
        ];
        let codes: Vec<&str> = all.iter().map(WhyNot::code).collect();
        assert_eq!(codes, WhyNot::ALL);
    }
}
