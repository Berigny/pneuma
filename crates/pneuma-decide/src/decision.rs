//! A run of a set over a batch's facts, and the decision read from it with
//! its run stamp (profile contract, section 3.4; design 9, "How a decision
//! is recorded and replayed").

use std::collections::{BTreeMap, BTreeSet};

use pneuma_profile::{Conclusion, Period, RuleSetRef, RunStamp, Seq};
use pneuma_rules::{Atom, Candidate, Compiled, Fate, Run};

use crate::error::DecideError;

/// What a run decides, with the stamp an event that records it carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision<T> {
    /// The decision, read from the run's held atoms and its candidates'
    /// fates, and from nothing beside them (contract, section 1.2).
    pub value: T,
    /// The run stamp: the seq read, the period, the set with its hash, the
    /// engine, and each held atom with the rules that gave it and the
    /// overturn conditions that refused another way to it.
    pub stamp: RunStamp,
    /// Every rule whose candidate held, sorted.
    pub rules: Vec<String>,
    /// Every overturn condition that overturned some candidate, sorted.
    pub overturns: Vec<String>,
}

/// Runs a set over facts a builder wrote. A fact the set refuses is
/// [`DecideError::BadFact`]: the builder and the set disagree, which no
/// shipped pair does.
pub(crate) fn run_over<'c>(c: &'c Compiled, atoms: &[Atom]) -> Result<Run<'c>, DecideError> {
    let mut facts = c.facts();
    for a in atoms {
        facts.insert(a.clone()).map_err(|e| DecideError::BadFact {
            set: c.id().to_string(),
            code: e.code(),
        })?;
    }
    pneuma_rules::run(&facts).map_err(DecideError::Run)
}

/// Every candidate of the run, stage by stage.
pub(crate) fn all<'r>(r: &'r Run) -> impl Iterator<Item = &'r Candidate> {
    r.trace().stages.iter().flat_map(|s| &s.candidates)
}

/// The one candidate of `rule` with `head`, or none; a second is
/// [`DecideError::NotRead`].
pub(crate) fn one<'r>(
    r: &'r Run,
    rule: &str,
    head: &Atom,
) -> Result<Option<&'r Candidate>, DecideError> {
    let mut found = all(r).filter(|k| k.rule == rule && k.head == *head);
    let first = found.next();
    if found.next().is_some() {
        return Err(not_read(r, format!("{rule} has two candidates for {head}")));
    }
    Ok(first)
}

/// A run the decision cannot read.
pub(crate) fn not_read(r: &Run, what: String) -> DecideError {
    DecideError::NotRead {
        set: r.compiled().id().to_string(),
        what,
    }
}

/// The decision with its stamp: `read` the batch's seq, `period` that
/// seq's period (profile contract, section 7). Each held atom names the
/// rules whose candidates gave it and the overturn conditions that
/// overturned another candidate of the same head; no first-slice run reads
/// a similarity fact, so the stamp names no model.
pub(crate) fn decided<T>(r: &Run, read: Seq, period: Period, value: T) -> Decision<T> {
    let mut by_head: BTreeMap<&Atom, (BTreeSet<String>, BTreeSet<String>)> = BTreeMap::new();
    let mut overturns = BTreeSet::new();
    for k in all(r) {
        let entry = by_head.entry(&k.head).or_default();
        match k.fate {
            Fate::Held => {
                entry.0.insert(k.rule.clone());
            }
            Fate::Overturned => {
                entry.1.extend(k.by.iter().cloned());
                overturns.extend(k.by.iter().cloned());
            }
            _ => {}
        }
    }
    let set = r.compiled().id().to_string();
    let mut rules = BTreeSet::new();
    let conclusions = r
        .held()
        .into_iter()
        .map(|atom| {
            let (gave, refused) = by_head.remove(&atom).unwrap_or_default();
            rules.extend(gave.iter().cloned());
            Conclusion {
                set: set.clone(),
                atom: atom.into_parts(),
                rules: gave.into_iter().collect(),
                overturns: refused.into_iter().collect(),
            }
        })
        .collect();
    Decision {
        value,
        stamp: RunStamp {
            read,
            period,
            rules: vec![RuleSetRef {
                set,
                hash: r.compiled().hash().to_string(),
            }],
            engine: true,
            conclusions,
            model: None,
        },
        rules: rules.into_iter().collect(),
        overturns: overturns.into_iter().collect(),
    }
}
