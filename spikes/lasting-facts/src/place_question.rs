//! E59-T05. Closed question forms select ranges on the facts already
//! checked for this client, project, log head and day. The ordinary
//! result is never filtered through the ranges.

use pneuma_profile::{FactLog, RecordId};
use pneuma_recall::{ExactIndex, RecallError, Scope, TextSource, Verifier};
use pneuma_state::State;
use pneuma_vault::Key;
use std::collections::{BTreeMap, BTreeSet};

use crate::axes::{Axes, Error, Predicate, Query, Rows, Snapshot, Subject};
use crate::derived::PREDICATES;
use crate::valid_time::Claim;

pub const VERSION: &str = "lasting-facts-questions/0";
pub const BASE: &str = "lasting-facts-predicates/0";

/// A and B are exact subjects. I is the literal subject I. D and E each consume a day or a
/// four-day period and its unsigned decimal. Every other token is
/// literal. The list admits only questions, never an assertion.
pub const FORMS: &[(&str, &str)] = &[
    ("allergic-to", "What is A allergic to"),
    ("allergic-to", "What am I allergic to"),
    ("born-in", "Where was A born"),
    ("leaves", "Where does A leave"),
    ("leaves", "Where did A leave on D"),
    ("lives-in", "Where does A live"),
    ("lives-in", "Where do I live"),
    ("lives-in", "Which city do I live in"),
    ("lives-in", "Where do A and B live now"),
    ("lives-in", "Which towns are home to A and B today"),
    ("lives-in", "Where did A live on D"),
    ("lives-in", "Which town was home to A on D"),
    ("lives-in", "Where did A live on D and where on E"),
    ("lives-in", "Which towns mark the move by A between D and E"),
    ("visits", "Where does A visit"),
    ("visits", "Where did A visit on D"),
    ("works-at", "Where does A work"),
    ("works-at", "Where do I work"),
    ("works-at", "Where did A work on D"),
];

/// One point in valid time. The date in "on day 8" asks about the
/// value in force then, including a fact that started on day 3.
/// Its start day, if known, must be at most 8. Absence of an explicit
/// date means no restriction at all on start day.
#[derive(Clone, Debug)]
pub struct Leg {
    pub as_of: u64,
    pub range: Query,
}

fn parse(text: &str, key: &Key, today: u64) -> Option<Vec<Leg>> {
    if BASE != PREDICATES.version {
        return None;
    }
    let text = text.trim().strip_suffix('?')?;
    for &(predicate, template) in FORMS {
        if let Some(legs) = fit(text, template, Predicate::of(predicate)?, key, today) {
            return Some(legs);
        }
    }
    None
}

fn fit(
    text: &str,
    template: &str,
    predicate: Predicate,
    key: &Key,
    today: u64,
) -> Option<Vec<Leg>> {
    let mut words = text.split_whitespace();
    let mut subjects = Vec::new();
    let mut times = Vec::new();
    for pattern in template.split_whitespace() {
        let word = words.next()?;
        match pattern {
            "I" if word != "I" => return None,
            "A" | "B" | "I" => {
                let id = Subject::of(key, word);
                if subjects.contains(&id) {
                    return None;
                }
                subjects.push(id);
            }
            "D" | "E" => {
                let n = words.next()?;
                if !n.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                let n = n.parse::<u64>().ok()?;
                let day = if word.eq_ignore_ascii_case("day") {
                    n
                } else if word.eq_ignore_ascii_case("period") {
                    n.checked_mul(4)?
                } else {
                    return None;
                };
                if day > today || times.last().is_some_and(|&last| day <= last) {
                    return None;
                }
                times.push(day);
            }
            fixed if fixed.eq_ignore_ascii_case(word) => {}
            _ => return None,
        }
    }
    if words.next().is_some() {
        return None;
    }
    let dated = !times.is_empty();
    if !dated {
        times.push(today);
    }
    let mut out = Vec::new();
    for subject in subjects {
        for &as_of in &times {
            out.push(Leg {
                as_of,
                range: Query {
                    subject: Some(subject..=subject),
                    predicate: Some(predicate..=predicate),
                    day: dated.then_some(0..=as_of),
                    ..Query::default()
                },
            });
        }
    }
    Some(out)
}

/// Restrict the evidence *before* resolution. An out-of-scope statement
/// cannot replace a value or provide a missing subject.
pub struct InScope<'a> {
    pub index: &'a ExactIndex,
    pub scope: Scope,
    pub verify: &'a dyn Verifier,
}

impl Verifier for InScope<'_> {
    fn verified(&self, id: &RecordId) -> Result<bool, RecallError> {
        if !self
            .index
            .doc(id)
            .is_some_and(|doc| doc.scope == self.scope)
        {
            return Ok(false);
        }
        self.verify.verified(id)
    }
}

impl InScope<'_> {
    /// Supply the same vault, fold, keyed index and clock as ordinary
    /// recall. There is no input for a proposed or scored fact.
    pub fn read<'a>(
        &'a self,
        log: &'a dyn FactLog,
        state: &'a State,
        texts: &dyn TextSource,
        key: &'a Key,
        today: u64,
    ) -> Result<Read<'a>, Error> {
        if self.index.seq() != state.head() {
            return Err(Error::DifferentHead);
        }
        Ok(Read {
            snapshot: Snapshot::read(log, state, texts, self, key, &[])?,
            key,
            today,
        })
    }
}

pub struct Read<'a> {
    snapshot: Snapshot<'a>,
    key: &'a Key,
    today: u64,
}

impl Read<'_> {
    pub fn questions(&self) -> Questions<'_> {
        Questions {
            read: self,
            days: BTreeMap::new(),
        }
    }
}

/// Cache resolutions only within this one read. The next log head must
/// have its own source checks and its own table.
pub struct Questions<'a> {
    read: &'a Read<'a>,
    days: BTreeMap<u64, Rows<'a>>,
}

#[derive(Default, Debug)]
pub struct Placement {
    legs: Vec<Leg>,
    claims: Vec<Claim>,
}

impl Placement {
    pub fn ranges(&self) -> &[Leg] {
        &self.legs
    }
    pub fn claims(&self) -> &[Claim] {
        &self.claims
    }

    /// Retain every ordinary candidate, even when the range is wrong.
    /// Only the new source ids are deduplicated. These are candidates for
    /// inspection. No hit, grade or use event is written.
    pub fn widen(&self, ordinary: &[RecordId]) -> Vec<RecordId> {
        self.widen_as(ordinary, Clone::clone)
    }

    /// The eval labels its candidates by scripted turn id. Map each
    /// checked citation to the corresponding id in that same script.
    pub fn widen_as<T: Ord + Clone>(&self, ordinary: &[T], id: impl Fn(&RecordId) -> T) -> Vec<T> {
        let mut out = ordinary.to_vec();
        let mut seen: BTreeSet<_> = ordinary.iter().cloned().collect();
        for claim in &self.claims {
            for source in &claim.fact.rests_on {
                let label = id(&source.record);
                if seen.insert(label.clone()) {
                    out.push(label);
                }
            }
        }
        out
    }
}

impl Questions<'_> {
    /// An unknown subject anywhere in a compound question cancels
    /// the entire placement. A partial match cannot stand for both.
    pub fn ask(&mut self, text: &str) -> Result<Placement, Error> {
        let Some(legs) = parse(text, self.read.key, self.read.today) else {
            return Ok(Placement::default());
        };
        let mut claims = BTreeMap::new();
        for leg in &legs {
            let rows = match self.days.entry(leg.as_of) {
                std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::btree_map::Entry::Vacant(e) => {
                    e.insert(self.read.snapshot.on(leg.as_of)?)
                }
            };
            let axes = Axes::new(rows);
            let identity = Query {
                subject: leg.range.subject.clone(),
                ..Query::default()
            };
            if axes.find(&identity).is_empty() {
                return Ok(Placement::default());
            }
            let mut found = axes.find(&leg.range);
            if leg.range.day.is_some() {
                // E52-T03 can still hold an undated statement on the
                // requested day. It has no start-day posting to search.
                let without_day = Query {
                    day: None,
                    ..leg.range.clone()
                };
                found.extend(
                    axes.find(&without_day)
                        .into_iter()
                        .filter(|&i| rows.all()[i].claim.from.is_none()),
                );
            }
            for i in found {
                let row = &rows.all()[i];
                claims.insert(row.id.clone(), row.claim.clone());
            }
        }
        Ok(Placement {
            legs,
            claims: claims.into_values().collect(),
        })
    }
}
