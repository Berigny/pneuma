//! A checked set, ready to run, and the facts a run reads
//! (`docs/contracts/reason.md`, sections 2, 3 and 4.1).
//!
//! [`compile`] runs the checker and keeps what every run needs: the set's id
//! and hash, its rules by id with their overturn conditions, its conflicts,
//! the outranking pairs with their transitive completion, and each
//! predicate's stage, all computed once.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::check::{check, completion, dependency_graph, Classes, Finding};
use crate::hash::hash;
use crate::set::{Atom, Conflict, Overturn, Predicate, Rule, RuleSet};
use crate::syntax::{is_value, MAX_CONSTANT};

/// A set the checker accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Compiled {
    pub(crate) rs: RuleSet,
    hash: String,
    rules: BTreeMap<String, Rule>,
    overturns_for: BTreeMap<String, Vec<Overturn>>,
    conflicts: Vec<Conflict>,
    outranking: BTreeSet<(String, String)>,
    stage: BTreeMap<String, u32>,
}

/// Check a set and compile it, or give every finding of the checker.
pub fn compile(rs: RuleSet) -> Result<Compiled, Vec<Finding>> {
    let findings = check(&rs);
    if !findings.is_empty() {
        return Err(findings);
    }
    let rules = rs.rules.iter().map(|r| (r.id.clone(), r.clone())).collect();
    let mut by_id: Vec<&Overturn> = rs.overturns.iter().collect();
    by_id.sort_by(|a, b| a.id.cmp(&b.id));
    let mut overturns_for: BTreeMap<String, Vec<Overturn>> = BTreeMap::new();
    for o in by_id {
        for target in &o.targets {
            overturns_for
                .entry(target.clone())
                .or_default()
                .push(o.clone());
        }
    }
    let mut conflicts = rs.conflicts.clone();
    conflicts.sort_by(|a, b| a.id.cmp(&b.id));
    let outranking = completion(
        rs.outranks
            .iter()
            .map(|p| (p.higher.as_str(), p.lower.as_str())),
    );
    let stage = stages(&rs);
    Ok(Compiled {
        hash: hash(&rs),
        rs,
        rules,
        overturns_for,
        conflicts,
        outranking,
        stage,
    })
}

/// Each declared derived predicate's stage (section 3.1). Derived
/// predicates joined by conflicts, directly or through a chain of them,
/// form one class and share one stage: one more than the highest stage of
/// every predicate their rules read, in their bodies or through the
/// overturn conditions targeting them, given predicates being stage 0, and
/// 1 when they read none.
fn stages(rs: &RuleSet) -> BTreeMap<String, u32> {
    let mut classes = Classes::default();
    for c in &rs.conflicts {
        let ps = c.predicates();
        if let (Some(first), Some(last)) = (ps.first(), ps.last()) {
            classes.join(first, last);
        }
    }
    // What each class reads: the source of every edge into one of its
    // predicates.
    let mut reads: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (source, targets) in dependency_graph(rs) {
        for target in targets {
            reads
                .entry(classes.find(&target))
                .or_default()
                .insert(source.clone());
        }
    }
    let derived: Vec<&str> = rs
        .predicates
        .values()
        .filter(|p| !p.origin.is_given())
        .map(|p| p.name.as_str())
        .collect();
    let mut by_class: BTreeMap<String, u32> =
        derived.iter().map(|p| (classes.find(p), 1)).collect();
    // The checker's loop and conflict-across-stages lints leave the classes
    // no cycle, so no chain of reads has as many links as there are
    // classes, and that many passes settle every stage. The bound keeps the
    // work finite whatever the set holds.
    for _ in 0..by_class.len() {
        let mut settled = true;
        for class in by_class.keys().cloned().collect::<Vec<_>>() {
            let read = reads.get(&class).into_iter().flatten();
            let highest = read
                .map(|source| by_class.get(&classes.find(source)).copied().unwrap_or(0))
                .max()
                .unwrap_or(0);
            if by_class.insert(class, highest + 1) != Some(highest + 1) {
                settled = false;
            }
        }
        if settled {
            break;
        }
    }
    derived
        .into_iter()
        .map(|p| (p.to_string(), by_class[&classes.find(p)]))
        .collect()
}

impl Compiled {
    /// The set as loaded.
    pub fn rule_set(&self) -> &RuleSet {
        &self.rs
    }

    /// The set's id.
    pub fn id(&self) -> &str {
        self.rs.id()
    }

    /// The set's hash, `sha256:<hex>`.
    pub fn hash(&self) -> &str {
        &self.hash
    }

    /// The rules, by id: a checked set holds each id once.
    pub fn rules(&self) -> &BTreeMap<String, Rule> {
        &self.rules
    }

    /// The overturn conditions targeting a rule, sorted by id.
    pub fn overturns_for(&self, rule: &str) -> &[Overturn] {
        self.overturns_for
            .get(rule)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    /// The conflicts, sorted by id.
    pub fn conflicts(&self) -> &[Conflict] {
        &self.conflicts
    }

    /// Whether one rule outranks another, by the declared pairs or their
    /// transitive completion.
    pub fn outranks(&self, higher: &str, lower: &str) -> bool {
        self.outranking
            .contains(&(higher.to_string(), lower.to_string()))
    }

    /// The code refusing one fact, or `None` when the set takes it: the
    /// first of section 4.1's checks that applies.
    pub fn fact_error(&self, atom: &Atom) -> Option<FactError> {
        if atom.parts().is_empty() {
            return Some(FactError::BadAtom);
        }
        let Some(p) = self.rs.predicates.get(atom.predicate()) else {
            return Some(FactError::UnknownPredicate);
        };
        if !p.origin.is_given() {
            return Some(FactError::NotGiven);
        }
        if atom.args().len() != p.args.len() {
            return Some(FactError::BadAtom);
        }
        let fits = |(kind, value): (&crate::set::Kind, &String)| {
            value.len() <= MAX_CONSTANT && is_value(kind, value, &self.rs.enums)
        };
        if !p.args.iter().zip(atom.args()).all(fits) {
            return Some(FactError::BadValue);
        }
        None
    }

    /// An empty set of facts for this set.
    pub fn facts(&self) -> Facts<'_> {
        Facts {
            compiled: self,
            atoms: BTreeSet::new(),
        }
    }

    /// The declared predicate of a name.
    pub fn predicate(&self, name: &str) -> Option<&Predicate> {
        self.rs.predicates.get(name)
    }

    /// A declared predicate's stage: 0 for a given one, from 1 for a
    /// derived one (section 3.1); `None` for an undeclared name.
    pub fn stage(&self, predicate: &str) -> Option<u32> {
        let p = self.rs.predicates.get(predicate)?;
        if p.origin.is_given() {
            return Some(0);
        }
        self.stage.get(predicate).copied()
    }

    /// The highest stage: a run has one stage for each number from 1 to
    /// this, and none when the set declares no derived predicate.
    pub fn stages(&self) -> u32 {
        self.stage.values().copied().max().unwrap_or(0)
    }

    /// The derived predicates of one stage, sorted.
    pub fn stage_predicates(&self, stage: u32) -> Vec<String> {
        self.stage
            .iter()
            .filter(|(_, &s)| s == stage)
            .map(|(name, _)| name.clone())
            .collect()
    }
}

/// Why a fact is refused before any run (section 4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum FactError {
    /// An undeclared predicate.
    #[error("unknown-predicate")]
    UnknownPredicate,
    /// A derived predicate, which only rules conclude.
    #[error("not-given")]
    NotGiven,
    /// Not a non-empty list of strings, or not the predicate's arity.
    #[error("bad-atom")]
    BadAtom,
    /// An argument longer than 128 characters or not of its kind.
    #[error("bad-value")]
    BadValue,
}

impl FactError {
    /// Every code, in the contract's order.
    pub const ALL: [FactError; 4] = [
        FactError::UnknownPredicate,
        FactError::NotGiven,
        FactError::BadAtom,
        FactError::BadValue,
    ];

    /// The code's kebab-case spelling.
    pub fn code(self) -> &'static str {
        match self {
            FactError::UnknownPredicate => "unknown-predicate",
            FactError::NotGiven => "not-given",
            FactError::BadAtom => "bad-atom",
            FactError::BadValue => "bad-value",
        }
    }
}

/// The facts of one run: ground atoms of given predicates, each checked
/// against its set as it is added. They are a set: one fact given twice is
/// one fact.
#[derive(Clone)]
pub struct Facts<'c> {
    pub(crate) compiled: &'c Compiled,
    pub(crate) atoms: BTreeSet<Atom>,
}

impl Facts<'_> {
    /// Add a fact, or refuse it and leave the facts as they were.
    pub fn insert(&mut self, atom: Atom) -> Result<(), FactError> {
        match self.compiled.fact_error(&atom) {
            Some(code) => Err(code),
            None => {
                self.atoms.insert(atom);
                Ok(())
            }
        }
    }

    /// The facts, sorted.
    pub fn atoms(&self) -> &BTreeSet<Atom> {
        &self.atoms
    }

    /// The number of distinct facts.
    pub fn len(&self) -> usize {
        self.atoms.len()
    }

    /// Whether there are no facts.
    pub fn is_empty(&self) -> bool {
        self.atoms.is_empty()
    }
}

impl fmt::Debug for Facts<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Facts")
            .field("set", &self.compiled.id())
            .field("atoms", &self.atoms)
            .finish()
    }
}
