//! A run (`docs/contracts/reason.md`, sections 3 and 4): stages in order,
//! each from scratch; one stage's candidates, fixed rules, overturn
//! conditions, blocking and outranking; the undecided records; the limits;
//! and the trace that why and why not read (section 5). Each function
//! names the step of the Python reference (`tools/ref/reason.py`, `run`)
//! it matches.
//!
//! A run that fails concludes nothing: [`run`] gives a [`RunError`] and no
//! [`Run`], so there is no partial result (foundation section 3.3).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

use crate::compile::{Compiled, Facts};
use crate::set::{Atom, Conflict, Limit, Rule, RuleKind, Status};
use crate::syntax::{is_var, UNDECIDED};
use crate::why::{self, Why, WhyNot};
use crate::Param;

/// What a stage did with one candidate (section 4.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Fate {
    /// Its head is held: a fixed rule's, or a default rule's that every
    /// rival's rule is outranked by its team.
    Held,
    /// An overturn condition targeting its rule matched.
    Overturned,
    /// A held fixed head conflicts with its head.
    Blocked,
    /// A rival head's team outranks its whole team.
    Outranked,
    /// Neither held nor outranked.
    Undecided,
}

impl Fate {
    /// Every fate, in the contract's order.
    pub const ALL: [Fate; 5] = [
        Fate::Held,
        Fate::Overturned,
        Fate::Blocked,
        Fate::Outranked,
        Fate::Undecided,
    ];

    /// The fate's spelling in a trace.
    pub fn code(self) -> &'static str {
        match self {
            Fate::Held => "held",
            Fate::Overturned => "overturned",
            Fate::Blocked => "blocked",
            Fate::Outranked => "outranked",
            Fate::Undecided => "undecided",
        }
    }

    /// The member under which a trace names what decided this fate: the
    /// overturn conditions, the fixed rules, the outranking rules or the
    /// rivals. A held candidate names none.
    pub fn by_member(self) -> Option<&'static str> {
        match self {
            Fate::Held => None,
            Fate::Overturned => Some("overturned_by"),
            Fate::Blocked => Some("blocked_by"),
            Fate::Outranked => Some("outranked_by"),
            Fate::Undecided => Some("against"),
        }
    }
}

impl fmt::Display for Fate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// One rule instance of a stage: a rule whose body matched under one
/// binding, and its fate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    /// The rule's id.
    pub rule: String,
    /// The rule's kind.
    pub kind: RuleKind,
    /// Its head, instantiated.
    pub head: Atom,
    /// Its body, instantiated and sorted; a repeat stays.
    pub body: Vec<Atom>,
    /// What the stage did with it.
    pub fate: Fate,
    /// The ids that decided its fate, sorted: the overturn conditions that
    /// matched, the fixed rules that block it, the rules that outrank its
    /// team, or the rivals' rules its team does not outrank. Empty for a
    /// held candidate.
    pub by: Vec<String>,
}

impl Candidate {
    /// Its body, fate and what decided it, as why not lists a refused
    /// candidate.
    pub(crate) fn refusal(&self) -> Refusal<'_> {
        Refusal(self)
    }
}

impl Serialize for Candidate {
    /// `{rule, kind, head, body, fate}`, and the fate's member when it has
    /// one (section 4.6).
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("rule", &self.rule)?;
        map.serialize_entry("kind", &self.kind)?;
        map.serialize_entry("head", &self.head)?;
        map.serialize_entry("body", &self.body)?;
        map.serialize_entry("fate", self.fate.code())?;
        if let Some(member) = self.fate.by_member() {
            map.serialize_entry(member, &self.by)?;
        }
        map.end()
    }
}

/// A refused candidate as why not writes it: `{body, fate}` and the fate's
/// member.
pub(crate) struct Refusal<'a>(&'a Candidate);

impl Serialize for Refusal<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("body", &self.0.body)?;
        map.serialize_entry("fate", self.0.fate.code())?;
        if let Some(member) = self.0.fate.by_member() {
            map.serialize_entry(member, &self.0.by)?;
        }
        map.end()
    }
}

/// A key that a stage left undecided under one conflict (section 4.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Undecided {
    /// The conflict's id.
    pub conflict: String,
    /// The key.
    pub key: Vec<String>,
    /// The undecided heads, sorted.
    pub heads: Vec<Atom>,
    /// Their teams' rules and those of their unbeaten rivals, sorted.
    pub rules: Vec<String>,
}

impl Undecided {
    /// The built-in atom `["undecided:<conflict>", key...]` that a later
    /// stage reads in place of either rival.
    pub fn atom(&self) -> Atom {
        Atom::new(std::iter::once(format!("{UNDECIDED}{}", self.conflict)).chain(self.key.clone()))
    }
}

/// What one stage did (section 4.6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Stage {
    /// Its number, from 1.
    pub stage: u32,
    /// The derived predicates of this stage, sorted.
    pub predicates: Vec<String>,
    /// Every candidate, sorted by rule and then body.
    pub candidates: Vec<Candidate>,
    /// The heads it holds, sorted.
    pub held: Vec<Atom>,
    /// The keys it leaves undecided, sorted by conflict and then key.
    pub undecided: Vec<Undecided>,
}

/// A run's trace: one entry per stage, from 1 to the set's highest, empty
/// stages included. Why and why not read it and nothing else of the run's
/// work.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Trace {
    /// The stages, in order.
    pub stages: Vec<Stage>,
}

/// A run that concluded nothing (section 4.5).
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RunError {
    /// A limit's total was exceeded at a stage; stage 0 for the facts.
    #[error("limit: {limit} exceeded at stage {stage}")]
    Limit {
        /// The limit.
        limit: Limit,
        /// The stage at which its total passed it.
        stage: u32,
    },
    /// Two held fixed heads conflict.
    #[error("fixed-conflict at stage {stage}: {}", rules.join(", "))]
    FixedConflict {
        /// The stage.
        stage: u32,
        /// Every fixed rule of the clash, sorted.
        rules: Vec<String>,
    },
}

impl RunError {
    /// Every code, in the contract's order.
    pub const ALL: [&'static str; 2] = ["limit", "fixed-conflict"];

    /// The error's code.
    pub fn code(&self) -> &'static str {
        match self {
            RunError::Limit { .. } => "limit",
            RunError::FixedConflict { .. } => "fixed-conflict",
        }
    }

    /// The stage it stopped at.
    pub fn stage(&self) -> u32 {
        match self {
            RunError::Limit { stage, .. } | RunError::FixedConflict { stage, .. } => *stage,
        }
    }
}

impl Serialize for RunError {
    /// `{code, stage}`, with `limit` naming the limit or `rules` the fixed
    /// rules of the clash (section 4.5).
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("code", self.code())?;
        match self {
            RunError::Limit { limit, stage } => {
                map.serialize_entry("limit", limit.code())?;
                map.serialize_entry("stage", stage)?;
            }
            RunError::FixedConflict { stage, rules } => {
                map.serialize_entry("stage", stage)?;
                map.serialize_entry("rules", rules)?;
            }
        }
        map.end()
    }
}

/// A run that concluded: its facts and its trace. What it holds and leaves
/// undecided, and why and why not, are views of the trace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run<'c> {
    compiled: &'c Compiled,
    facts: BTreeSet<Atom>,
    trace: Trace,
}

impl<'c> Run<'c> {
    /// The set it ran.
    pub fn compiled(&self) -> &'c Compiled {
        self.compiled
    }

    /// Its facts, each once.
    pub fn facts(&self) -> &BTreeSet<Atom> {
        &self.facts
    }

    /// Its trace.
    pub fn trace(&self) -> &Trace {
        &self.trace
    }

    /// Every head some stage holds, sorted.
    pub fn held(&self) -> BTreeSet<Atom> {
        self.trace
            .stages
            .iter()
            .flat_map(|st| st.held.iter().cloned())
            .collect()
    }

    /// Every undecided record, sorted by conflict and then key.
    pub fn undecided(&self) -> Vec<&Undecided> {
        let mut out: Vec<&Undecided> = self
            .trace
            .stages
            .iter()
            .flat_map(|st| &st.undecided)
            .collect();
        out.sort_by(|a, b| (&a.conflict, &a.key).cmp(&(&b.conflict, &b.key)));
        out
    }

    /// Why an atom holds: a fact, a held head with the candidates that hold
    /// it, or an undecided key written as its built-in atom; `None`
    /// otherwise (section 5.1). It reads the facts and the trace only.
    pub fn why(&self, atom: &Atom) -> Option<Why> {
        why::why(&self.facts, &self.trace, atom)
    }

    /// Why a rule does not conclude a head (section 5.2). It reads the set's
    /// rules and parameters, the facts and the trace only, and never
    /// depends on the order in which body atoms are tried.
    pub fn why_not(&self, rule: &str, head: &Atom) -> WhyNot {
        why::why_not(self.compiled, &self.facts, &self.trace, rule, head)
    }
}

impl Serialize for Run<'_> {
    /// `{held, undecided, trace}` (section 4.6).
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(3))?;
        map.serialize_entry("held", &self.held())?;
        map.serialize_entry("undecided", &self.undecided())?;
        map.serialize_entry("trace", &self.trace)?;
        map.end()
    }
}

/// Variables and their values.
pub(crate) type Binding = BTreeMap<String, String>;

/// The readable atoms of one predicate or built-in, each once, with an
/// index from each argument position's values to the atoms holding them
/// there.
#[derive(Clone, Debug, Default)]
struct Known {
    atoms: Vec<Atom>,
    seen: BTreeSet<Atom>,
    at: Vec<BTreeMap<String, Vec<usize>>>,
}

/// What a stage's rules read, by predicate or built-in name: the facts,
/// and what earlier stages held or left undecided.
#[derive(Clone, Debug, Default)]
pub(crate) struct Readable {
    by_name: BTreeMap<String, Known>,
}

impl Readable {
    /// Nothing readable.
    pub(crate) fn new() -> Readable {
        Readable::default()
    }

    /// Add one atom, once.
    fn add(&mut self, atom: &Atom) {
        let known = self
            .by_name
            .entry(atom.predicate().to_string())
            .or_default();
        if !known.seen.insert(atom.clone()) {
            return;
        }
        let i = known.atoms.len();
        for (p, value) in atom.args().iter().enumerate() {
            if known.at.len() <= p {
                known.at.push(BTreeMap::new());
            }
            if let Some(index) = known.at.get_mut(p) {
                index.entry(value.clone()).or_default().push(i);
            }
        }
        known.atoms.push(atom.clone());
    }

    /// The readable atoms an atom can match under a binding: those of its
    /// name holding, at the position of a constant or bound variable that
    /// the fewest of them hold, that value; every atom of its name when no
    /// position is fixed.
    fn probe<'r>(&'r self, atom: &Atom, binding: &Binding) -> Probe<'r> {
        let none = Probe::Picks(&[], [].iter());
        let Some(known) = self.by_name.get(atom.predicate()) else {
            return none;
        };
        let mut best: Option<&'r [usize]> = None;
        for (p, arg) in atom.args().iter().enumerate() {
            let value = if is_var(arg) {
                match binding.get(arg) {
                    Some(value) => value,
                    None => continue,
                }
            } else {
                arg
            };
            let Some(picks) = known.at.get(p).and_then(|index| index.get(value)) else {
                return none;
            };
            if best.is_none_or(|b| picks.len() < b.len()) {
                best = Some(picks);
            }
        }
        match best {
            Some(picks) => Probe::Picks(&known.atoms, picks.iter()),
            None => Probe::All(known.atoms.iter()),
        }
    }
}

/// The atoms [`Readable::probe`] picks: every atom of a name, or those at
/// the indices of one group.
enum Probe<'r> {
    All(std::slice::Iter<'r, Atom>),
    Picks(&'r [Atom], std::slice::Iter<'r, usize>),
}

impl<'r> Iterator for Probe<'r> {
    type Item = &'r Atom;

    fn next(&mut self) -> Option<&'r Atom> {
        match self {
            Probe::All(atoms) => atoms.next(),
            Probe::Picks(atoms, picks) => picks.next().and_then(|&i| atoms.get(i)),
        }
    }
}

/// Add atoms to what later stages read.
pub(crate) fn add_readable<'a>(readable: &mut Readable, atoms: impl IntoIterator<Item = &'a Atom>) {
    for atom in atoms {
        readable.add(atom);
    }
}

/// Extend a binding in place so that a pattern matches a readable atom of
/// its arity, pushing each variable it binds onto `added`; false at the
/// first argument that differs. The caller removes what was added.
fn extend<'p>(pattern: &'p Atom, known: &Atom, b: &mut Binding, added: &mut Vec<&'p str>) -> bool {
    for (arg, value) in pattern.args().iter().zip(known.args()) {
        if !is_var(arg) {
            if arg != value {
                return false;
            }
        } else if let Some(bound) = b.get(arg) {
            if bound != value {
                return false;
            }
        } else {
            b.insert(arg.clone(), value.clone());
            added.push(arg);
        }
    }
    true
}

/// Each extension of a binding under which an atom matches one readable
/// atom (`_match`). Only the atoms the index picks are tried, and a
/// binding is copied only once it matches.
pub(crate) fn matches(atom: &Atom, binding: &Binding, readable: &Readable) -> Vec<Binding> {
    let mut out = Vec::new();
    let mut b = binding.clone();
    for known in readable.probe(atom, binding) {
        if known.args().len() != atom.args().len() {
            continue;
        }
        let mut added = Vec::new();
        if extend(atom, known, &mut b, &mut added) {
            out.push(b.clone());
        }
        for v in added {
            b.remove(v);
        }
    }
    out
}

/// The bindings a stage's joins have formed, which `max_candidates`
/// bounds (section 4.5). The count runs over the whole run, and a join
/// stops as soon as it passes the limit.
struct Formed {
    total: usize,
    limit: u64,
    stage: u32,
}

impl Formed {
    /// Count one more binding.
    fn add(&mut self) -> Result<(), RunError> {
        self.total = self.total.saturating_add(1);
        if exceeds(self.total, self.limit) {
            return Err(RunError::Limit {
                limit: Limit::MaxCandidates,
                stage: self.stage,
            });
        }
        Ok(())
    }
}

/// What completed stages tell a status built-in, read from their trace
/// entries (`Seen`): every candidate's head, every held head and every
/// undecided key.
#[derive(Clone, Debug, Default)]
pub(crate) struct Seen {
    heads: BTreeSet<Atom>,
    held: BTreeSet<Atom>,
    records: BTreeSet<(String, Vec<String>)>,
}

impl Seen {
    /// What the given completed stages left.
    pub(crate) fn new<'s>(stages: impl IntoIterator<Item = &'s Stage>) -> Seen {
        let mut seen = Seen::default();
        for st in stages {
            seen.add(st);
        }
        seen
    }

    /// Add one completed stage.
    fn add(&mut self, st: &Stage) {
        self.heads
            .extend(st.candidates.iter().map(|cand| cand.head.clone()));
        self.held.extend(st.held.iter().cloned());
        self.records.extend(
            st.undecided
                .iter()
                .map(|rec| (rec.conflict.clone(), rec.key.clone())),
        );
    }
}

/// Whether a ground status built-in holds of what completed stages left
/// (`status_holds`, section 4.4), in the first-matching order of the
/// subject walk's statuses. Its claim is unresolved when it is not held, no
/// held atom conflicts with it and a conflict naming its predicate left its
/// key undecided; unknown when no candidate has it as its head, no held atom
/// conflicts with it and no such key is undecided.
pub(crate) fn status_holds(c: &Compiled, atom: &Atom, seen: &Seen) -> bool {
    let (Some((status, _)), Some(claim)) = (atom.status(), atom.claim()) else {
        return false;
    };
    let keyed: Vec<(&Conflict, Vec<String>)> = c
        .conflicts()
        .iter()
        .filter_map(|conflict| conflict.key_of(&claim).map(|key| (conflict, key)))
        .collect();
    let opposite = keyed
        .iter()
        .any(|(conflict, _)| seen.held.iter().any(|h| conflict.joins(&claim, h)));
    let undecided = keyed
        .into_iter()
        .any(|(conflict, key)| seen.records.contains(&(conflict.id.clone(), key)));
    match status {
        Status::Unknown => !seen.heads.contains(&claim) && !opposite && !undecided,
        Status::Unresolved => !seen.held.contains(&claim) && !opposite && undecided,
    }
}

/// Whether a test, a comparison or a status built-in, holds under a binding
/// that binds its variables (`_test`).
pub(crate) fn test(c: &Compiled, atom: &Atom, binding: &Binding, seen: &Seen) -> bool {
    if atom.is_comparison() {
        return holds(c, atom, binding);
    }
    status_holds(c, &instantiate(atom, binding), seen)
}

/// Whether a binding binds every variable of an atom (`_ready`).
pub(crate) fn ready(atom: &Atom, binding: &Binding) -> bool {
    atom.variables().all(|v| binding.contains_key(v))
}

/// One join's body, split into the atoms it matches, in the body's sorted
/// order, and its tests: comparisons and status built-ins.
struct Join<'a> {
    c: &'a Compiled,
    atoms: Vec<&'a Atom>,
    tests: Vec<&'a Atom>,
    readable: &'a Readable,
    seen: &'a Seen,
}

impl Join<'_> {
    /// Match atoms `i..` depth first, extending `b` in place. A binding
    /// that matches the next atom, and under which each test whose last
    /// unbound variable it has just bound holds, is counted, then extended;
    /// one that matches every atom is kept.
    fn walk(
        &self,
        i: usize,
        b: &mut Binding,
        formed: &mut Formed,
        out: &mut BTreeSet<Binding>,
    ) -> Result<(), RunError> {
        let Some(&atom) = self.atoms.get(i) else {
            out.insert(b.clone());
            return Ok(());
        };
        for known in self.readable.probe(atom, b) {
            if known.args().len() != atom.args().len() {
                continue;
            }
            let mut added = Vec::new();
            let fits = extend(atom, known, b, &mut added)
                && self
                    .tests
                    .iter()
                    .filter(|t| t.variables().any(|v| added.contains(&v)) && ready(t, b))
                    .all(|t| test(self.c, t, b, self.seen));
            let step = if fits {
                formed.add().and_then(|()| self.walk(i + 1, b, formed, out))
            } else {
                Ok(())
            };
            for v in added {
                b.remove(v);
            }
            step?;
        }
        Ok(())
    }
}

/// Every binding, extending `start`, under which each predicate and
/// `undecided` atom of a body matches and each test holds, each once and
/// sorted (`join`). The atoms are matched depth first in the body's sorted
/// order, each test, a comparison or a status built-in, tested as soon as
/// its variables are bound, and each binding the join forms is counted
/// (section 4.5): one for each binding of the first i atoms, from the
/// first atom to the last, under which they match and every test whose
/// variables are bound holds, or the start binding when the body has no
/// atom to match. A start that fails a test forms nothing. `seen` is what
/// completed stages left, which status built-ins read.
fn join(
    c: &Compiled,
    body: &BTreeSet<Atom>,
    start: &Binding,
    readable: &Readable,
    seen: &Seen,
    formed: &mut Formed,
) -> Result<BTreeSet<Binding>, RunError> {
    let join = Join {
        c,
        atoms: body.iter().filter(|a| !a.is_test()).collect(),
        tests: body.iter().filter(|a| a.is_test()).collect(),
        readable,
        seen,
    };
    let mut out = BTreeSet::new();
    let fits = join
        .tests
        .iter()
        .filter(|t| ready(t, start))
        .all(|t| test(c, t, start, seen));
    if !fits {
        return Ok(out);
    }
    if join.atoms.is_empty() {
        formed.add()?;
    }
    join.walk(0, &mut start.clone(), formed, &mut out)?;
    Ok(out)
}

/// Two decimals without leading zeros, compared as the integers they
/// write, of any size.
fn compare_decimals(a: &str, b: &str) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

/// Whether a comparison `[at-least | below, ?v, param]` holds under a
/// binding (`_holds`): `at-least` when the variable's count is at least the
/// parameter, `below` when it is less, both exact (section 1.4). A count is
/// a decimal without leading zeros, so never below a negative parameter.
pub(crate) fn holds(c: &Compiled, test: &Atom, binding: &Binding) -> bool {
    let (Some(var), Some(name)) = (test.args().first(), test.args().get(1)) else {
        return false;
    };
    let Some(value) = binding.get(var) else {
        return false;
    };
    let order = match c.rs.params.get(name) {
        Some(Param::Integer(n)) => match u64::try_from(*n) {
            Ok(n) => compare_decimals(value, &n.to_string()),
            Err(_) => Ordering::Greater,
        },
        Some(Param::Decimal(digits)) => compare_decimals(value, digits),
        _ => return false,
    };
    match test.predicate() {
        "at-least" => order != Ordering::Less,
        _ => order == Ordering::Less,
    }
}

/// An atom with its bound variables replaced by their values; an unbound
/// variable stays (`instantiate`).
pub(crate) fn instantiate(atom: &Atom, binding: &Binding) -> Atom {
    Atom::new(
        atom.parts()
            .iter()
            .map(|a| binding.get(a).cloned().unwrap_or_else(|| a.clone())),
    )
}

/// Ground atoms grouped by conflict and key: two atoms can conflict under
/// a conflict only when each has a key under it and the keys are equal,
/// so only atoms of one group are compared.
struct Keyed<'a> {
    atoms: Vec<&'a Atom>,
    groups: BTreeMap<(usize, Vec<String>), Vec<usize>>,
}

impl<'a> Keyed<'a> {
    fn new(c: &Compiled, atoms: Vec<&'a Atom>) -> Keyed<'a> {
        let mut groups: BTreeMap<(usize, Vec<String>), Vec<usize>> = BTreeMap::new();
        for (i, atom) in atoms.iter().enumerate() {
            for (k, conflict) in c.conflicts().iter().enumerate() {
                if let Some(key) = conflict.key_of(atom) {
                    groups.entry((k, key)).or_default().push(i);
                }
            }
        }
        Keyed { atoms, groups }
    }

    /// The atom at an index of the list it was built from.
    fn atom(&self, i: usize) -> &'a Atom {
        self.atoms[i]
    }

    /// The indices of the atoms that conflict with `x` under the `k`th
    /// conflict.
    fn under(&self, k: usize, conflict: &Conflict, x: &Atom) -> Vec<usize> {
        let Some(key) = conflict.key_of(x) else {
            return Vec::new();
        };
        self.groups
            .get(&(k, key))
            .into_iter()
            .flatten()
            .copied()
            .filter(|&j| conflict.joins(x, self.atoms[j]))
            .collect()
    }

    /// The indices of the atoms that conflict with `x` under some conflict
    /// of the set, each once.
    fn rivals(&self, c: &Compiled, x: &Atom) -> BTreeSet<usize> {
        c.conflicts()
            .iter()
            .enumerate()
            .flat_map(|(k, conflict)| self.under(k, conflict, x))
            .collect()
    }
}

/// Whether team `t` dominates team `u`: every rule of `u` is outranked by
/// some rule of `t` (section 4.3).
fn dominates(c: &Compiled, t: &BTreeSet<&str>, u: &BTreeSet<&str>) -> bool {
    u.iter().all(|y| t.iter().any(|x| c.outranks(x, y)))
}

/// Whether a total passes its limit.
fn exceeds(total: usize, limit: u64) -> bool {
    u64::try_from(total).unwrap_or(u64::MAX) > limit
}

/// One rule instance while its stage is decided.
struct Instance<'r> {
    rule: &'r Rule,
    binding: Binding,
    head: Atom,
    body: Vec<Atom>,
}

/// Every instance of every rule whose head is of stage `s`, rules by id and
/// each rule's bindings sorted, each binding its joins form counted.
fn instances<'r>(
    c: &'r Compiled,
    s: u32,
    readable: &Readable,
    seen: &Seen,
    formed: &mut Formed,
) -> Result<Vec<Instance<'r>>, RunError> {
    let mut out = Vec::new();
    for rule in c.rules().values() {
        if c.stage(rule.head.predicate()) != Some(s) {
            continue;
        }
        for binding in join(c, &rule.body, &Binding::new(), readable, seen, formed)? {
            let mut body: Vec<Atom> = rule.body.iter().map(|a| instantiate(a, &binding)).collect();
            body.sort();
            out.push(Instance {
                rule,
                head: instantiate(&rule.head, &binding),
                binding,
                body,
            });
        }
    }
    Ok(out)
}

/// For each instance, the overturn conditions that match it (section 4.2,
/// step 3); none for a fixed instance. Each condition is joined once per
/// binding a default instance gives the condition's variables, and every
/// binding that join forms is counted (section 4.5).
fn overturned<'c>(
    c: &'c Compiled,
    cands: &[Instance<'_>],
    readable: &Readable,
    seen: &Seen,
    formed: &mut Formed,
) -> Result<Vec<BTreeSet<&'c str>>, RunError> {
    let mut tested: BTreeMap<(&str, Binding), bool> = BTreeMap::new();
    let mut out = Vec::with_capacity(cands.len());
    for x in cands {
        let mut by = BTreeSet::new();
        if x.rule.kind == RuleKind::Default {
            for o in c.overturns_for(&x.rule.id) {
                let vars: BTreeSet<&str> = o.body.iter().flat_map(Atom::variables).collect();
                let shared: Binding = x
                    .binding
                    .iter()
                    .filter(|(v, _)| vars.contains(v.as_str()))
                    .map(|(v, value)| (v.clone(), value.clone()))
                    .collect();
                let key = (o.id.as_str(), shared);
                let hit = match tested.get(&key) {
                    Some(&hit) => hit,
                    None => {
                        let hit = !join(c, &o.body, &key.1, readable, seen, formed)?.is_empty();
                        tested.insert(key, hit);
                        hit
                    }
                };
                if hit {
                    by.insert(o.id.as_str());
                }
            }
        }
        out.push(by);
    }
    Ok(out)
}

/// Run a compiled set over its facts (section 4). The facts carry the set
/// they were checked against, so a run never reads facts another set
/// checked. A limit passed or two conflicting fixed heads give a
/// [`RunError`] and no run.
pub fn run<'c>(facts: &Facts<'c>) -> Result<Run<'c>, RunError> {
    let c = facts.compiled;
    let limits = c.rs.limits;
    if exceeds(facts.atoms.len(), limits.max_facts) {
        return Err(RunError::Limit {
            limit: Limit::MaxFacts,
            stage: 0,
        });
    }
    let mut readable = Readable::new();
    add_readable(&mut readable, &facts.atoms);
    let mut trace = Trace::default();
    let mut seen = Seen::default();
    let mut held_so_far: BTreeSet<Atom> = BTreeSet::new();
    let mut formed_so_far: usize = 0;
    for s in 1..=c.stages() {
        // Every binding the stage's joins form counts against
        // max_candidates, before the fixed rules are compared (4.5).
        let mut formed = Formed {
            total: formed_so_far,
            limit: limits.max_candidates,
            stage: s,
        };
        let cands = instances(c, s, &readable, &seen, &mut formed)?;
        let overturned_by = overturned(c, &cands, &readable, &seen, &mut formed)?;
        formed_so_far = formed.total;
        let stage = decide(c, s, &cands, &overturned_by)?;
        held_so_far.extend(stage.held.iter().cloned());
        if exceeds(held_so_far.len(), limits.max_held) {
            return Err(RunError::Limit {
                limit: Limit::MaxHeld,
                stage: s,
            });
        }
        add_readable(&mut readable, &stage.held);
        let builtins: Vec<Atom> = stage.undecided.iter().map(Undecided::atom).collect();
        add_readable(&mut readable, &builtins);
        seen.add(&stage);
        trace.stages.push(stage);
    }
    Ok(Run {
        compiled: c,
        facts: facts.atoms.clone(),
        trace,
    })
}

/// One stage's fixed rules, blocking, outranking and undecided records,
/// as its trace entry (section 4.2 to 4.4), given which overturn
/// conditions match each instance. Heads are compared only within their
/// group of [`Keyed`].
fn decide(
    c: &Compiled,
    s: u32,
    cands: &[Instance<'_>],
    overturned_by: &[BTreeSet<&str>],
) -> Result<Stage, RunError> {
    let fixed: Vec<&Instance<'_>> = cands
        .iter()
        .filter(|x| x.rule.kind == RuleKind::Fixed)
        .collect();
    let fixed_heads = Keyed::new(c, fixed.iter().map(|x| &x.head).collect());
    let clash: BTreeSet<&str> = fixed
        .iter()
        .filter(|x| !fixed_heads.rivals(c, &x.head).is_empty())
        .map(|x| x.rule.id.as_str())
        .collect();
    if !clash.is_empty() {
        return Err(RunError::FixedConflict {
            stage: s,
            rules: clash.into_iter().map(String::from).collect(),
        });
    }

    // Overturned, then blocked; what is left survives.
    let mut refused: BTreeMap<usize, (Fate, BTreeSet<&str>)> = BTreeMap::new();
    for (i, x) in cands.iter().enumerate() {
        if x.rule.kind == RuleKind::Fixed {
            continue;
        }
        if let Some(by) = overturned_by.get(i).filter(|by| !by.is_empty()) {
            refused.insert(i, (Fate::Overturned, by.clone()));
            continue;
        }
        let blocked_by: BTreeSet<&str> = fixed_heads
            .rivals(c, &x.head)
            .into_iter()
            .map(|j| fixed[j].rule.id.as_str())
            .collect();
        if !blocked_by.is_empty() {
            refused.insert(i, (Fate::Blocked, blocked_by));
        }
    }
    let mut team: BTreeMap<&Atom, BTreeSet<&str>> = BTreeMap::new();
    for (i, x) in cands.iter().enumerate() {
        if x.rule.kind == RuleKind::Default && !refused.contains_key(&i) {
            team.entry(&x.head).or_default().insert(&x.rule.id);
        }
    }
    let heads = Keyed::new(c, team.keys().copied().collect());

    // Each surviving head: held, outranked or undecided (section 4.3). A
    // rival's rules are its head's team.
    let mut fate_of: BTreeMap<&Atom, (Fate, BTreeSet<&str>)> = BTreeMap::new();
    for (&h, mine) in &team {
        let rivals: Vec<&BTreeSet<&str>> = heads
            .rivals(c, h)
            .into_iter()
            .map(|j| &team[heads.atom(j)])
            .collect();
        if rivals
            .iter()
            .all(|theirs| theirs.iter().all(|r| mine.iter().any(|x| c.outranks(x, r))))
        {
            fate_of.insert(h, (Fate::Held, BTreeSet::new()));
            continue;
        }
        let winners: Vec<&BTreeSet<&str>> = rivals
            .iter()
            .copied()
            .filter(|theirs| dominates(c, theirs, mine))
            .collect();
        if winners.is_empty() {
            let against = rivals
                .iter()
                .filter(|theirs| !dominates(c, mine, theirs))
                .flat_map(|theirs| theirs.iter().copied())
                .collect();
            fate_of.insert(h, (Fate::Undecided, against));
        } else {
            let by = winners
                .into_iter()
                .flatten()
                .copied()
                .filter(|x| mine.iter().any(|y| c.outranks(x, y)))
                .collect();
            fate_of.insert(h, (Fate::Outranked, by));
        }
    }

    // The undecided records, conflict by conflict (section 4.4).
    let mut undecided = Vec::new();
    for (k, conflict) in c.conflicts().iter().enumerate() {
        let mut heads_of: BTreeMap<Vec<String>, BTreeSet<&Atom>> = BTreeMap::new();
        let mut rules_of: BTreeMap<Vec<String>, BTreeSet<&str>> = BTreeMap::new();
        for (&h, mine) in &team {
            let Some(key) = conflict.key_of(h) else {
                continue;
            };
            if fate_of[h].0 != Fate::Undecided {
                continue;
            }
            let unbeaten: Vec<&BTreeSet<&str>> = heads
                .under(k, conflict, h)
                .into_iter()
                .map(|j| &team[heads.atom(j)])
                .filter(|theirs| !dominates(c, mine, theirs))
                .collect();
            if unbeaten.is_empty() {
                continue;
            }
            heads_of.entry(key.clone()).or_default().insert(h);
            let rules = rules_of.entry(key).or_default();
            rules.extend(mine);
            rules.extend(unbeaten.into_iter().flatten());
        }
        for (key, hs) in heads_of {
            let rules = rules_of.remove(&key).unwrap_or_default();
            undecided.push(Undecided {
                conflict: conflict.id.clone(),
                key,
                heads: hs.into_iter().cloned().collect(),
                rules: rules.into_iter().map(String::from).collect(),
            });
        }
    }

    let held: BTreeSet<Atom> = fixed
        .iter()
        .map(|x| x.head.clone())
        .chain(
            fate_of
                .iter()
                .filter(|(_, (fate, _))| *fate == Fate::Held)
                .map(|(h, _)| (*h).clone()),
        )
        .collect();

    let mut candidates: Vec<Candidate> = cands
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let (fate, by) = match (x.rule.kind, refused.get(&i)) {
                (RuleKind::Fixed, _) => (Fate::Held, Vec::new()),
                (_, Some((fate, by))) => (*fate, by.iter().map(|s| s.to_string()).collect()),
                (_, None) => {
                    let (fate, by) = &fate_of[&x.head];
                    (*fate, by.iter().map(|s| s.to_string()).collect())
                }
            };
            Candidate {
                rule: x.rule.id.clone(),
                kind: x.rule.kind,
                head: x.head.clone(),
                body: x.body.clone(),
                fate,
                by,
            }
        })
        .collect();
    // A stable sort, so two instances of one rule with one sorted body keep
    // the order of their bindings: each binding compared as its (variable,
    // value) pairs, sorted by variable, strings by their bytes (4.6).
    candidates.sort_by(|a, b| (&a.rule, &a.body).cmp(&(&b.rule, &b.body)));

    Ok(Stage {
        stage: s,
        predicates: c.stage_predicates(s),
        candidates,
        held: held.into_iter().collect(),
        undecided,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compile, parse_toml};

    fn set(params: &str) -> Compiled {
        let text = format!(
            r#"id = "pneuma-rules-compare/0"
engine = "pneuma-reason/0"
enums = {{ x = ["y"] }}
params = {{ {params} }}
limits = {{ max_facts = 10, max_candidates = 10, max_held = 10 }}
predicate = [
  {{ name = "n", args = ["count"], origin = "checked" }},
  {{ name = "p", args = ["count"], origin = "derived" }},
]
rule = [{{ id = "r", kind = "default", head = ["p", "?c"], body = [["n", "?c"], ["at-least", "?c", "k"]] }}]
"#
        );
        compile(parse_toml(&text).unwrap()).unwrap()
    }

    fn test_of(cmp: &str, value: &str, c: &Compiled) -> bool {
        let binding: Binding = [("?c".to_string(), value.to_string())].into();
        holds(c, &Atom::new([cmp, "?c", "k"]), &binding)
    }

    #[test]
    fn comparisons_are_exact_at_every_size() {
        for (param, value, at_least) in [
            ("k = 2", "1", false),
            ("k = 2", "2", true),
            ("k = 2", "10", true),
            ("k = 0", "0", true),
            ("k = -1", "0", true),
            ("k = -70", "0", true),
            ("k = 9007199254740991", "9007199254740990", false),
            ("k = 9007199254740991", "9007199254740991", true),
            ("k = \"9007199254740993\"", "9007199254740992", false),
            ("k = \"9007199254740993\"", "9007199254740993", true),
            ("k = \"9007199254740993\"", "9007199254740994", true),
            ("k = \"10\"", "9", false),
            ("k = \"10\"", "11", true),
            ("k = \"0\"", "0", true),
        ] {
            let c = set(param);
            assert_eq!(test_of("at-least", value, &c), at_least, "{param} {value}");
            assert_eq!(test_of("below", value, &c), !at_least, "{param} {value}");
        }
        // A variable no binding holds, or a parameter no integer or decimal
        // is, makes no comparison hold.
        let c = set("k = 2, e = { enum = \"x\", values = [\"y\"] }");
        assert!(!holds(
            &c,
            &Atom::new(["at-least", "?d", "k"]),
            &Binding::new()
        ));
        let binding: Binding = [("?c".to_string(), "5".to_string())].into();
        assert!(!holds(&c, &Atom::new(["at-least", "?c", "e"]), &binding));
        assert!(!holds(&c, &Atom::new(["below", "?c", "zz"]), &binding));
        assert!(!holds(&c, &Atom::new(["at-least"]), &binding));
    }

    #[test]
    fn instantiating_keeps_unbound_variables() {
        let binding: Binding = [("?t".to_string(), "t1".to_string())].into();
        assert_eq!(
            instantiate(&Atom::new(["link", "?t", "?u", "t2"]), &binding),
            Atom::new(["link", "t1", "?u", "t2"])
        );
    }

    #[test]
    fn matching_binds_each_variable_once() {
        let mut readable = Readable::new();
        let known = [
            Atom::new(["link", "t1", "t1"]),
            Atom::new(["link", "t1", "t2"]),
            Atom::new(["link", "t2"]),
        ];
        add_readable(&mut readable, &known);
        let same = matches(&Atom::new(["link", "?x", "?x"]), &Binding::new(), &readable);
        assert_eq!(same.len(), 1);
        assert_eq!(same[0].get("?x").map(String::as_str), Some("t1"));
        let any = matches(&Atom::new(["link", "t1", "?y"]), &Binding::new(), &readable);
        assert_eq!(any.len(), 2);
        let bound: Binding = [("?y".to_string(), "t2".to_string())].into();
        assert_eq!(
            matches(&Atom::new(["link", "?x", "?y"]), &bound, &readable).len(),
            1
        );
        assert!(matches(&Atom::new(["link", "t2", "?y"]), &Binding::new(), &readable).is_empty());
        assert!(matches(&Atom::new(["none", "?y"]), &Binding::new(), &readable).is_empty());
    }

    #[test]
    fn a_probe_tries_the_fewest_atoms_a_fixed_position_allows() {
        let mut readable = Readable::new();
        let known = [
            Atom::new(["link", "t1", "t1"]),
            Atom::new(["link", "t1", "t2"]),
            Atom::new(["link", "t2", "t1"]),
            Atom::new(["link", "t3", "t1"]),
            Atom::new(["link", "t2"]),
        ];
        add_readable(&mut readable, &known);
        add_readable(&mut readable, &known[..1]);
        let tried = |parts: &[&str], binding: &Binding| -> Vec<Atom> {
            readable
                .probe(&Atom::new(parts.iter().copied()), binding)
                .cloned()
                .collect()
        };
        let none = Binding::new();
        assert_eq!(tried(&["link", "?x", "?y"], &none), known);
        assert_eq!(tried(&["link", "?x", "t2"], &none), [known[1].clone()]);
        assert_eq!(tried(&["link", "t1", "t2"], &none), [known[1].clone()]);
        assert_eq!(
            tried(&["link", "t1", "t1"], &none),
            [known[0].clone(), known[1].clone()]
        );
        assert_eq!(
            tried(&["link", "?x", "t1"], &none),
            [known[0].clone(), known[2].clone(), known[3].clone()]
        );
        let bound: Binding = [("?x".to_string(), "t3".to_string())].into();
        assert_eq!(tried(&["link", "?x", "t1"], &bound), [known[3].clone()]);
        // Of two groups of one size, the first position's.
        assert_eq!(tried(&["link", "t3", "t2"], &none), [known[3].clone()]);
        assert!(tried(&["link", "t9", "?y"], &none).is_empty());
        assert!(tried(&["none", "?y"], &none).is_empty());
    }

    #[test]
    fn a_join_counts_what_it_forms_and_stops_past_the_limit() {
        let c = set("k = 2");
        let mut readable = Readable::new();
        for n in 1..=5 {
            add_readable(
                &mut readable,
                &[
                    Atom::new(["a".to_string(), n.to_string()]),
                    Atom::new(["b".to_string(), n.to_string()]),
                ],
            );
        }
        let body: BTreeSet<Atom> = [Atom::new(["a", "?x"]), Atom::new(["b", "?y"])].into();
        let formed_by = |limit: u64| {
            let mut formed = Formed {
                total: 0,
                limit,
                stage: 3,
            };
            let out = join(
                &c,
                &body,
                &Binding::new(),
                &readable,
                &Seen::default(),
                &mut formed,
            );
            (out.map(|b| b.len()), formed.total)
        };
        // 5 bindings of `a`, then 25 of both.
        assert_eq!(formed_by(30), (Ok(25), 30));
        let past = RunError::Limit {
            limit: Limit::MaxCandidates,
            stage: 3,
        };
        assert_eq!(formed_by(29), (Err(past.clone()), 30));
        assert_eq!(formed_by(7), (Err(past), 8));

        // A comparison is tested as soon as its variable is bound, so a
        // binding that fails it is not counted; a body with no atom to
        // match counts its start.
        let tested: BTreeSet<Atom> =
            [Atom::new(["a", "?c"]), Atom::new(["at-least", "?c", "k"])].into();
        let mut formed = Formed {
            total: 10,
            limit: 100,
            stage: 1,
        };
        let out = join(
            &c,
            &tested,
            &Binding::new(),
            &readable,
            &Seen::default(),
            &mut formed,
        );
        assert_eq!(out.map(|b| b.len()), Ok(4));
        assert_eq!(formed.total, 14);
        let out = join(
            &c,
            &BTreeSet::new(),
            &Binding::new(),
            &readable,
            &Seen::default(),
            &mut formed,
        );
        assert_eq!(out.map(|b| b.len()), Ok(1));
        assert_eq!(formed.total, 15);
        let low: Binding = [("?c".to_string(), "1".to_string())].into();
        let out = join(&c, &tested, &low, &readable, &Seen::default(), &mut formed);
        assert_eq!(out.map(|b| b.len()), Ok(0));
        assert_eq!(formed.total, 15);
    }

    #[test]
    fn heads_are_compared_only_within_a_conflict_and_key() {
        let c = compile(
            parse_toml(
                r#"id = "pneuma-rules-keyed/0"
engine = "pneuma-reason/0"
enums = { thing = ["t1", "t2", "t3"], choice = ["one", "two"] }
limits = { max_facts = 10, max_candidates = 10, max_held = 10 }
predicate = [
  { name = "a", args = ["enum:thing"], origin = "checked" },
  { name = "f", args = ["enum:thing", "enum:choice"], origin = "derived" },
  { name = "g", args = ["enum:choice", "enum:thing"], origin = "derived" },
]
rule = [
  { id = "rf", kind = "default", head = ["f", "?t", "one"], body = [["a", "?t"]] },
  { id = "rg", kind = "default", head = ["g", "one", "?t"], body = [["a", "?t"]] },
]
conflict = [
  { id = "pc", a = "f", b = "g", key_a = [1], key_b = [0], may_be_undecided = true },
  { id = "fc", predicate = "f", key = [0], may_be_undecided = true },
]
"#,
            )
            .unwrap(),
        )
        .unwrap();
        let atoms = [
            Atom::new(["f", "t1", "one"]),
            Atom::new(["f", "t1", "two"]),
            Atom::new(["f", "t2", "one"]),
            Atom::new(["g", "one", "t1"]),
            Atom::new(["g", "two", "t2"]),
        ];
        let keyed = Keyed::new(&c, atoms.iter().collect());
        let rivals = |parts: [&str; 3]| -> Vec<usize> {
            keyed.rivals(&c, &Atom::new(parts)).into_iter().collect()
        };
        assert_eq!(rivals(["f", "t1", "one"]), [1, 3]);
        assert_eq!(rivals(["f", "t2", "one"]), [3]);
        assert_eq!(rivals(["g", "two", "t2"]), [1]);
        assert_eq!(rivals(["f", "t3", "two"]), [4]);
        assert!(rivals(["a", "t1", "one"]).is_empty());
        // The conflicts sort by id: `fc`, then `pc`.
        let [fc, pc] = c.conflicts() else {
            panic!("two conflicts")
        };
        let f = Atom::new(["f", "t1", "one"]);
        assert_eq!(keyed.under(0, fc, &f), [1]);
        assert_eq!(keyed.under(1, pc, &f), [3]);
        assert_eq!(keyed.atom(3), &atoms[3]);
    }

    #[test]
    fn totals_pass_a_limit_only_when_greater() {
        assert!(!exceeds(4, 4));
        assert!(exceeds(5, 4));
        assert!(!exceeds(0, 0));
    }

    #[test]
    fn codes_are_spelled_as_the_contract_writes_them() {
        let fates: Vec<&str> = Fate::ALL.iter().map(|f| f.code()).collect();
        assert_eq!(
            fates,
            ["held", "overturned", "blocked", "outranked", "undecided"]
        );
        for f in Fate::ALL {
            assert_eq!(f.to_string(), f.code());
            assert_eq!(f.by_member().is_none(), f == Fate::Held);
        }
        let errors = [
            RunError::Limit {
                limit: Limit::MaxHeld,
                stage: 3,
            },
            RunError::FixedConflict {
                stage: 2,
                rules: vec!["f1".into(), "f2".into()],
            },
        ];
        let codes: Vec<&str> = errors.iter().map(RunError::code).collect();
        assert_eq!(codes, RunError::ALL);
        assert_eq!(errors[0].stage(), 3);
        assert_eq!(errors[1].stage(), 2);
        assert_eq!(errors[0].to_string(), "limit: max_held exceeded at stage 3");
        assert_eq!(errors[1].to_string(), "fixed-conflict at stage 2: f1, f2");
        let built_in = Undecided {
            conflict: "xy".into(),
            key: vec!["t1".into()],
            heads: Vec::new(),
            rules: Vec::new(),
        };
        assert_eq!(built_in.atom(), Atom::new(["undecided:xy", "t1"]));
    }
}
