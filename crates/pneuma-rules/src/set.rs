//! A loaded rule set and its parts (`docs/contracts/reason.md`, section 1).
//!
//! Lists whose order carries no meaning are sets here: an enum's values, an
//! enum list's values, a body and an overturn condition's targets. Each is
//! refused at load when it holds a repeat, so nothing is lost. Lists whose
//! order the checker reads, or that may hold one id twice in a set the
//! checker refuses, stay lists: rules, overturn conditions, conflicts and
//! outranking pairs.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Serialize, Serializer};

use crate::syntax::{COMPARISONS, UNDECIDED, UNKNOWN, UNRESOLVED};

/// The engine every shipped set names, `pneuma-reason/0`.
pub const ENGINE_ID: &str = "pneuma-reason/0";

/// An engine a set may name, and runs under (section 1.1, reading 71).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Engine {
    /// `pneuma-reason/0`: the engine of every shipped set.
    Reason0,
    /// `pneuma-reason/1`: `pneuma-reason/0` with requests for a check and
    /// the status built-ins (sections 1.2 and 1.4).
    Reason1,
}

impl Engine {
    /// Every engine, in the contract's order.
    pub const ALL: [Engine; 2] = [Engine::Reason0, Engine::Reason1];

    /// The engine's id, as a set names it.
    pub fn code(self) -> &'static str {
        match self {
            Engine::Reason0 => ENGINE_ID,
            Engine::Reason1 => "pneuma-reason/1",
        }
    }

    /// The engine a spelling names, or `None`.
    pub fn parse(text: &str) -> Option<Engine> {
        Engine::ALL.into_iter().find(|e| e.code() == text)
    }
}

impl fmt::Display for Engine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// What a status built-in reads of its claim (section 4.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Status {
    /// `unknown:<predicate>`: no support on either side.
    Unknown,
    /// `unresolved:<predicate>`: its key left undecided.
    Unresolved,
}

/// The status a built-in's first element names, and its claim's
/// predicate; `None` for any other first element.
pub(crate) fn status_of(name: &str) -> Option<(Status, &str)> {
    if let Some(claim) = name.strip_prefix(UNKNOWN) {
        return Some((Status::Unknown, claim));
    }
    name.strip_prefix(UNRESOLVED)
        .map(|claim| (Status::Unresolved, claim))
}

/// An atom: a predicate name, then its arguments. An argument that starts
/// with `?` is a variable. Atoms order as lists of strings, element by
/// element, a list before any longer list it begins (section 4.6).
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Atom(Vec<String>);

impl Atom {
    /// An atom from its parts: the predicate name first.
    pub fn new<I, S>(parts: I) -> Atom
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Atom(parts.into_iter().map(Into::into).collect())
    }

    /// Every part, the predicate name first.
    pub fn parts(&self) -> &[String] {
        &self.0
    }

    /// The parts, given back.
    pub fn into_parts(self) -> Vec<String> {
        self.0
    }

    /// The first part: a predicate, a comparison or a built-in. Empty for an
    /// empty atom, which only a refused fact can be.
    pub fn predicate(&self) -> &str {
        self.0.first().map(String::as_str).unwrap_or_default()
    }

    /// The parts after the first.
    pub fn args(&self) -> &[String] {
        self.0.get(1..).unwrap_or_default()
    }

    /// Whether this is a comparison, `at-least` or `below`.
    pub fn is_comparison(&self) -> bool {
        COMPARISONS.contains(&self.predicate())
    }

    /// The conflict a built-in `undecided:<conflict id>` atom names.
    pub fn undecided_conflict(&self) -> Option<&str> {
        self.predicate().strip_prefix(UNDECIDED)
    }

    /// The status a status built-in reads, and its claim's predicate.
    pub fn status(&self) -> Option<(Status, &str)> {
        status_of(self.predicate())
    }

    /// The claim a status built-in names: its predicate's atom with its
    /// arguments.
    pub fn claim(&self) -> Option<Atom> {
        let (_, predicate) = self.status()?;
        Some(Atom::new(
            std::iter::once(predicate).chain(self.args().iter().map(String::as_str)),
        ))
    }

    /// Whether this is a test: a comparison or a status built-in, which
    /// binds nothing and is tested once its variables are bound.
    pub fn is_test(&self) -> bool {
        self.is_comparison() || self.status().is_some()
    }

    /// The variables among the arguments, in order, repeats included.
    pub fn variables(&self) -> impl Iterator<Item = &str> {
        self.args()
            .iter()
            .map(String::as_str)
            .filter(|a| crate::syntax::is_var(a))
    }
}

impl fmt::Display for Atom {
    /// `name(arg, arg)`, as the contract writes atoms in prose.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}({})", self.predicate(), self.args().join(", "))
    }
}

impl Serialize for Atom {
    /// A list of strings, the predicate first, as the vectors write atoms.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

/// The kind of a predicate's argument (section 1.2).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// `sha256:` and 64 lowercase hex digits.
    Record,
    /// A decimal without leading zeros.
    Seq,
    /// A decimal without leading zeros.
    Period,
    /// A decimal without leading zeros; the only kind a comparison reads.
    Count,
    /// A category address.
    Address,
    /// One of the six modes.
    Mode,
    /// A place source: `default`, `model` or `person`.
    Source,
    /// A value of the named enum.
    Enum(String),
}

impl Kind {
    /// The kind a spelling names, or `None` when it names none. An
    /// `enum:<name>` kind names its enum whether or not the set declares it.
    pub fn parse(text: &str) -> Option<Kind> {
        Some(match text {
            "record" => Kind::Record,
            "seq" => Kind::Seq,
            "period" => Kind::Period,
            "count" => Kind::Count,
            "address" => Kind::Address,
            "mode" => Kind::Mode,
            "source" => Kind::Source,
            _ => {
                let name = text.strip_prefix("enum:")?;
                if !crate::syntax::is_name(name) {
                    return None;
                }
                Kind::Enum(name.to_string())
            }
        })
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Kind::Record => f.write_str("record"),
            Kind::Seq => f.write_str("seq"),
            Kind::Period => f.write_str("period"),
            Kind::Count => f.write_str("count"),
            Kind::Address => f.write_str("address"),
            Kind::Mode => f.write_str("mode"),
            Kind::Source => f.write_str("source"),
            Kind::Enum(name) => write!(f, "enum:{name}"),
        }
    }
}

/// Where a predicate's atoms come from (section 1.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Origin {
    /// Given by the caller, from a check that plain code made.
    Checked,
    /// Given by the caller, from inference (design section 9, "Inference
    /// proposes").
    Inferred,
    /// Concluded by rules.
    Derived,
    /// Concluded by rules: a request for a check, which only a request
    /// reads (`pneuma-reason/1`, reading 69).
    Request,
    /// Given by the caller, from a client's hook input the app cannot
    /// check: a session, turn or prompt id, a parent session or the model's
    /// name (design section 9, "Reported facts"; `pneuma-reason/1`, reading
    /// 73). It keys and links; for `inferred-only-counted` it is inferred.
    Reported,
}

impl Origin {
    /// Every origin, in the contract's order.
    pub const ALL: [Origin; 5] = [
        Origin::Checked,
        Origin::Inferred,
        Origin::Derived,
        Origin::Request,
        Origin::Reported,
    ];

    /// The origin's spelling in a rule set.
    pub fn code(self) -> &'static str {
        match self {
            Origin::Checked => "checked",
            Origin::Inferred => "inferred",
            Origin::Derived => "derived",
            Origin::Request => "request",
            Origin::Reported => "reported",
        }
    }

    /// Whether atoms of this origin are given as facts.
    pub fn is_given(self) -> bool {
        matches!(self, Origin::Checked | Origin::Inferred | Origin::Reported)
    }
}

/// A declared predicate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Predicate {
    /// Its name.
    pub name: String,
    /// The kind of each argument, in order.
    pub args: Vec<Kind>,
    /// Where its atoms come from.
    pub origin: Origin,
    /// A given predicate a model can write (design section 9).
    pub model_writable: bool,
    /// A derived predicate whose conclusions are counted (design section 9:
    /// an evidence item, a confirmed link, a hit, eligibility, a band or an
    /// opening).
    pub counted: bool,
}

/// Whether a rule's conclusions stand against defaults (section 4.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RuleKind {
    /// A fixed rule: every candidate is held.
    Fixed,
    /// A default rule: a candidate can be overturned, blocked or outranked.
    Default,
}

impl RuleKind {
    /// The kind's spelling in a rule set.
    pub fn code(self) -> &'static str {
        match self {
            RuleKind::Fixed => "fixed",
            RuleKind::Default => "default",
        }
    }
}

impl fmt::Display for RuleKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl Serialize for RuleKind {
    /// Its spelling, as a run's trace writes it.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

/// A rule: when every body atom matches, its head is a candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// Its id, in the one space of ids it shares with overturn conditions
    /// and conflicts.
    pub id: String,
    /// Fixed or default.
    pub kind: RuleKind,
    /// The atom it concludes.
    pub head: Atom,
    /// Predicate atoms, comparisons and built-ins, as a set.
    pub body: BTreeSet<Atom>,
}

/// An overturn condition: when its body matches, a default candidate of its
/// targets is overturned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overturn {
    /// Its id.
    pub id: String,
    /// The rules it targets, as a set.
    pub targets: BTreeSet<String>,
    /// Predicate atoms, comparisons and built-ins, as a set.
    pub body: BTreeSet<Atom>,
}

/// What a conflict joins (section 4.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConflictForm {
    /// Two atoms of one predicate conflict when they differ and their keys
    /// are equal.
    Functional {
        /// The predicate.
        predicate: String,
        /// Key positions, in their declared order.
        key: Vec<u64>,
    },
    /// An atom of `a` and one of `b` conflict when their keys are equal.
    Pair {
        /// One predicate.
        a: String,
        /// The other predicate.
        b: String,
        /// `a`'s key positions, in their declared order.
        key_a: Vec<u64>,
        /// `b`'s key positions, in their declared order.
        key_b: Vec<u64>,
    },
}

/// A conflict between conclusions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    /// Its id, which the built-in `undecided:<id>` names.
    pub id: String,
    /// Functional or a pair.
    pub form: ConflictForm,
    /// Whether the checker may accept rules under it that no outranking
    /// decides (section 2.2, `unranked-conflict`).
    pub may_be_undecided: bool,
}

impl Conflict {
    /// The predicates it joins: one for a functional conflict, `a` and `b`
    /// for a pair.
    pub fn predicates(&self) -> Vec<&str> {
        match &self.form {
            ConflictForm::Functional { predicate, .. } => vec![predicate.as_str()],
            ConflictForm::Pair { a, b, .. } => vec![a.as_str(), b.as_str()],
        }
    }

    /// A ground atom's key under this conflict: its arguments at the key
    /// positions of its predicate, in their declared order. `None` when the
    /// atom is not of one of the conflict's predicates, or lacks a position.
    pub fn key_of(&self, atom: &Atom) -> Option<Vec<String>> {
        let positions = match &self.form {
            ConflictForm::Functional { predicate, key } if atom.predicate() == predicate => key,
            ConflictForm::Pair { a, key_a, .. } if atom.predicate() == a => key_a,
            ConflictForm::Pair { b, key_b, .. } if atom.predicate() == b => key_b,
            _ => return None,
        };
        positions
            .iter()
            .map(|&k| {
                usize::try_from(k)
                    .ok()
                    .and_then(|k| atom.args().get(k))
                    .cloned()
            })
            .collect()
    }

    /// Whether two ground atoms conflict under it (section 4.2): under a
    /// functional conflict, both are its predicate, they differ and their
    /// keys are equal; under a pair, one is `a`, the other `b`, and their
    /// keys are equal.
    pub fn joins(&self, x: &Atom, y: &Atom) -> bool {
        let sides = match &self.form {
            ConflictForm::Functional { predicate, .. } => {
                x.predicate() == predicate && y.predicate() == predicate && x != y
            }
            ConflictForm::Pair { a, b, .. } => {
                (x.predicate() == a && y.predicate() == b)
                    || (x.predicate() == b && y.predicate() == a)
            }
        };
        sides
            && match (self.key_of(x), self.key_of(y)) {
                (Some(kx), Some(ky)) => kx == ky,
                _ => false,
            }
    }
}

/// A declared outranking pair.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Outranks {
    /// The rule that outranks.
    pub higher: String,
    /// The rule it outranks.
    pub lower: String,
}

/// A limit on a run (section 4.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Limit {
    /// The facts, checked before stage 1.
    MaxFacts,
    /// The candidates of every stage so far.
    MaxCandidates,
    /// The conclusions held so far.
    MaxHeld,
}

impl Limit {
    /// Every limit, in the contract's order.
    pub const ALL: [Limit; 3] = [Limit::MaxFacts, Limit::MaxCandidates, Limit::MaxHeld];

    /// The limit's name in a rule set and in a run's error.
    pub fn code(self) -> &'static str {
        match self {
            Limit::MaxFacts => "max_facts",
            Limit::MaxCandidates => "max_candidates",
            Limit::MaxHeld => "max_held",
        }
    }
}

impl fmt::Display for Limit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// The three limits, each from 0 to 2^53 - 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Limits {
    /// `max_facts`.
    pub max_facts: u64,
    /// `max_candidates`.
    pub max_candidates: u64,
    /// `max_held`.
    pub max_held: u64,
}

impl Limits {
    /// One limit's value.
    pub fn get(&self, limit: Limit) -> u64 {
        match limit {
            Limit::MaxFacts => self.max_facts,
            Limit::MaxCandidates => self.max_candidates,
            Limit::MaxHeld => self.max_held,
        }
    }
}

/// A rule set that loaded: every check of section 1 passed. The checker
/// (section 2) may still refuse it; [`crate::compile`] runs the checker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleSet {
    pub(crate) id: String,
    pub(crate) engine: Engine,
    pub(crate) enums: BTreeMap<String, BTreeSet<String>>,
    pub(crate) params: BTreeMap<String, crate::Param>,
    pub(crate) predicates: BTreeMap<String, Predicate>,
    pub(crate) rules: Vec<Rule>,
    pub(crate) overturns: Vec<Overturn>,
    pub(crate) conflicts: Vec<Conflict>,
    pub(crate) outranks: Vec<Outranks>,
    pub(crate) limits: Limits,
}

impl RuleSet {
    /// The set's id, `pneuma-rules-<name>/<n>`.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The engine it names and runs under: [`ENGINE_ID`] for every shipped
    /// set.
    pub fn engine(&self) -> &'static str {
        self.engine.code()
    }

    /// The engine it names, as an [`Engine`].
    pub fn engine_kind(&self) -> Engine {
        self.engine
    }

    /// The declared enums and their values.
    pub fn enums(&self) -> &BTreeMap<String, BTreeSet<String>> {
        &self.enums
    }

    /// The parameters, by name.
    pub fn params(&self) -> &BTreeMap<String, crate::Param> {
        &self.params
    }

    /// The declared predicates, by name.
    pub fn predicates(&self) -> &BTreeMap<String, Predicate> {
        &self.predicates
    }

    /// The rules, as declared.
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    /// The overturn conditions, as declared.
    pub fn overturns(&self) -> &[Overturn] {
        &self.overturns
    }

    /// The conflicts, as declared.
    pub fn conflicts(&self) -> &[Conflict] {
        &self.conflicts
    }

    /// The declared outranking pairs.
    pub fn outranks(&self) -> &[Outranks] {
        &self.outranks
    }

    /// The limits.
    pub fn limits(&self) -> Limits {
        self.limits
    }
}
