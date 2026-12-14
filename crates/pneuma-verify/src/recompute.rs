//! What the verifier recomputes from the fact log (contract sections 5
//! and 6): the fold as of a seq, every written event replayed, and each
//! placed record's codes by the walk rule.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use pneuma_codes::NamedCode;
use pneuma_decide::Shipped;
use pneuma_lattice::{Dictionaries, DictionaryName, Place};
use pneuma_profile::{FactLog, Kind, MemFactLog, RecordId, RunStamp, Seq};
use pneuma_state::{verify_written, Counted, Mismatch, RecordView, State, WrittenFinding};
use pneuma_vault::RecordCodes;

use crate::finding::{Finding, Found, VerifyError};

/// The shipped rule sets, compiled once.
pub(crate) fn shipped() -> Result<&'static Shipped, VerifyError> {
    pneuma_decide::shipped().map_err(|_| VerifyError::Shipped("rules"))
}

/// The 703 dictionaries, loaded once.
pub(crate) fn dictionaries() -> Result<&'static Dictionaries, VerifyError> {
    static D: OnceLock<Option<Dictionaries>> = OnceLock::new();
    D.get_or_init(|| Dictionaries::load().ok())
        .as_ref()
        .ok_or(VerifyError::Shipped("dictionaries"))
}

/// The fold of a fact log as of a seq, with every written event replayed.
pub(crate) struct Recomputed {
    /// The fold, as of the seq, of the items it took.
    pub state: State,
    /// Items the fold refused, each `profile-invalid`, and each grade event
    /// that differs from its replay, `grade-mismatch`.
    pub findings: Vec<Found>,
    /// The state crate's other differences (contract, reading 9).
    pub deferred: Vec<WrittenFinding>,
    /// How many written events were replayed.
    pub events: u64,
}

/// Fold the fact log as of `at` and replay its written events. An item the
/// fold refuses is a `profile-invalid` finding naming the refusal's code,
/// and is left out, so that the items after it are still folded and their
/// events replayed (contract, reading 8).
pub(crate) fn recompute(facts: &MemFactLog, at: Seq) -> Result<Recomputed, VerifyError> {
    let shipped = shipped()?;
    let mut log = facts.clone();
    let mut findings = Vec::new();
    let mut done = None;
    // Each pass leaves one item out, so at most one pass more than the
    // log holds items.
    for _ in 0..=facts.items().len() {
        let refusal = match State::as_of(&log, at, shipped)
            .and_then(|state| Ok((state, verify_written(&log, at, shipped)?)))
        {
            Ok(folded) => {
                done = Some(folded);
                break;
            }
            Err(refusal) => refusal,
        };
        let code = refusal.error.code().to_string();
        // A refusal names the item's seq; one that names none, or an item
        // the log does not hold, cannot be left out: nothing is folded.
        let Some(item) = refusal
            .seq
            .and_then(|s| log.items().iter().find(|i| i.seq == s))
        else {
            return Err(VerifyError::Refused(code));
        };
        findings.push(Found {
            finding: Finding::ProfileInvalid,
            seq: Some(item.seq),
            record: Some(item.id.to_string()),
            factor: code,
        });
        let gone = item.seq;
        log = without(&log, gone);
    }
    let Some((state, written)) = done else {
        return Err(VerifyError::Refused("fold".to_string()));
    };
    let mut deferred = Vec::new();
    for w in written {
        if w.finding == Mismatch::Grade {
            findings.push(Found {
                finding: Finding::GradeMismatch,
                seq: Some(w.seq),
                record: Some(w.subject.clone()),
                factor: w.field.clone(),
            });
        } else {
            deferred.push(w);
        }
    }
    let events = log.upto(at).iter().filter(|i| written_by_fold(i)).count();
    Ok(Recomputed {
        state,
        findings,
        deferred,
        events: u64::try_from(events).unwrap_or(u64::MAX),
    })
}

/// A copy of a fact log without the item at `seq`.
fn without(log: &MemFactLog, seq: Seq) -> MemFactLog {
    let mut out = MemFactLog::new();
    for item in log.items().iter().filter(|i| i.seq != seq) {
        // Taken from a log that held them in order, so each is taken.
        let _ = out.push(item.clone());
    }
    out
}

/// Whether the fold writes this record: every grade event, and a link
/// event whose stamp names a rule set (state contract, reading 41).
fn written_by_fold(item: &pneuma_profile::LogItem) -> bool {
    match item.record.kind {
        Kind::Grade => true,
        Kind::Link => RunStamp::from_data(&item.record.data).is_some_and(|s| !s.rules.is_empty()),
        _ => false,
    }
}

/// Each graded record's grade as of the fold's head, by id.
pub(crate) fn grades(state: &State) -> Vec<(RecordId, String)> {
    state
        .records()
        .iter()
        .filter_map(|v| {
            Some((
                RecordId::parse(&v.record)?,
                v.graded.grade.name().to_string(),
            ))
        })
        .collect()
}

/// Each placed record's codes by name, as an export carries them (contract
/// section 6): the place's codes, then each "also" entry's, from the walk
/// rule. A record whose codes do not derive is a `code-mismatch` finding
/// naming the record and why.
pub(crate) fn placed_codes(
    state: &State,
    dictionaries: &Dictionaries,
) -> (RecordCodes, Vec<Found>) {
    let mut codes = RecordCodes::new();
    let mut findings = Vec::new();
    for view in state.records() {
        let Some(id) = RecordId::parse(&view.record) else {
            continue;
        };
        match codes_of(view, dictionaries) {
            Ok(Some(named)) => {
                codes.insert(id, named);
            }
            Ok(None) => {}
            Err(why) => findings.push(Found {
                finding: Finding::CodeMismatch,
                seq: Some(view.seq),
                record: Some(id.to_string()),
                factor: why.to_string(),
            }),
        }
    }
    (codes, findings)
}

/// A record's codes by name, or None when it has no place; the reason
/// when they do not derive. The walk reads its distinct verified
/// citations (`citation` items) and whether it has a constraint item and
/// an adaptation item (contract, reading 11).
pub(crate) fn codes_of(
    view: &RecordView,
    dictionaries: &Dictionaries,
) -> Result<Option<BTreeMap<String, String>>, &'static str> {
    let Some(placed) = &view.place else {
        return Ok(None);
    };
    let place = Place::parse(&placed.place).ok_or("place")?;
    let also = placed
        .also
        .iter()
        .map(|a| Place::parse(a).ok_or("also"))
        .collect::<Result<Vec<Place>, _>>()?;
    let citations = view
        .items
        .iter()
        .filter(|(item, _)| *item == Counted::Citation)
        .count();
    let record = pneuma_codes::Record {
        place,
        citations: u32::try_from(citations).unwrap_or(u32::MAX),
        constraint: view.counts.constraint > 0,
        adaptation: view.counts.adaptation > 0,
        also,
    };
    let named = record.codes(dictionaries).map_err(|_| "walk")?;
    Ok(Some(
        named
            .iter()
            .map(|c| (code_name(c), c.coordinate.to_string()))
            .collect(),
    ))
}

/// A code's name in an export: the codes crate's name (`place`,
/// `also-<address>`) for the lattice's code, and that name, a colon and
/// the dictionary's profile for a kinds dictionary's (contract, reading
/// 12).
pub fn code_name(code: &NamedCode) -> String {
    if code.profile == DictionaryName::Lattice.profile() {
        code.name.clone()
    } else {
        format!("{}:{}", code.name, code.profile)
    }
}

/// Each placed record's codes by name as of seq `at` of a fact log, as the
/// walk rule derives them: what a vault's export carries beside CER's
/// files ([`pneuma_vault::Vault::export`]), and what [`crate::verify_export`]
/// recomputes. A record whose codes do not derive is left out, and the
/// verifier reports it.
pub fn codes_as_of(facts: &MemFactLog, at: Seq) -> Result<RecordCodes, VerifyError> {
    let state = State::as_of(facts, at, shipped()?)
        .map_err(|r| VerifyError::Refused(r.error.code().to_string()))?;
    Ok(placed_codes(&state, dictionaries()?).0)
}
