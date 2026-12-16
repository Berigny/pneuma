//! The profile's log rules (profile contract, section 5.1, "Log rules"):
//! the checks that need the log, which the profile check leaves to the
//! verifier.

use std::collections::BTreeMap;

use pneuma_profile::{
    deterministic_at, parse_decimal, period_of, AtForm, FactLog, Kind, LogItem, MemFactLog,
    RecordId, Seq, Timestamp,
};

use crate::finding::{Finding, Found};

/// The first log rule each record breaks, as a `profile-invalid` finding
/// naming its field: `prev` names no earlier record of its subject and
/// kind; an event's `data.read` is no earlier seq; its `data.period` is not
/// that seq's; its `at` is not its deterministic `at`; or an
/// `erasure-reapplied` event names no tombstone of its own write batch
/// (reading 21).
pub(crate) fn log_rules(facts: &MemFactLog, received: &BTreeMap<u64, Timestamp>) -> Vec<Found> {
    facts
        .items()
        .iter()
        .filter_map(|item| {
            broken(facts, received, item).map(|field| Found {
                finding: Finding::ProfileInvalid,
                seq: Some(item.seq),
                record: Some(item.id.to_string()),
                factor: field.to_string(),
            })
        })
        .collect()
}

/// The field of the first log rule an item breaks, if any.
fn broken(
    facts: &MemFactLog,
    received: &BTreeMap<u64, Timestamp>,
    item: &LogItem,
) -> Option<&'static str> {
    let rec = &item.record;
    let Some(prev_ats) = prev_times(facts, item) else {
        return Some("prev");
    };
    if rec.kind == Kind::ErasureReapplied && !in_batch_of_tombstone(facts, received, item) {
        return Some("subject");
    }
    if rec.kind.at() != AtForm::Derived {
        return None;
    }
    let decimal = |field: &str| rec.data.get(field)?.as_text().and_then(parse_decimal);
    let Some(&time) = decimal("read")
        .filter(|&read| Seq(read) < item.seq)
        .and_then(|read| received.get(&read))
    else {
        return Some("data.read");
    };
    let period = decimal("period").and_then(|p| i64::try_from(p).ok());
    if period != Some(period_of(time).0) {
        return Some("data.period");
    }
    if rec.at != deterministic_at(time, &prev_ats) {
        return Some("at");
    }
    None
}

/// The times of the records an item's `prev` names, when each is an
/// earlier record of its kind and subject with a time that parses.
fn prev_times(facts: &MemFactLog, item: &LogItem) -> Option<Vec<Timestamp>> {
    let rec = &item.record;
    rec.prev
        .iter()
        .map(|p| {
            let held = facts
                .by_id(p)
                .filter(|h| h.seq < item.seq && h.record.kind == rec.kind)
                .filter(|h| h.record.subject == rec.subject)?;
            pneuma_evidence::time::parse(&held.record.at).ok()
        })
        .collect()
}

/// Whether an `erasure-reapplied` event follows the tombstone it names in
/// that tombstone's write batch: a run of items with one `received_at`
/// (state contract, section 1.1), so the two share it, the tombstone first.
fn in_batch_of_tombstone(
    facts: &MemFactLog,
    received: &BTreeMap<u64, Timestamp>,
    item: &LogItem,
) -> bool {
    let Some(tombstone) = RecordId::parse(&item.record.subject.key)
        .as_ref()
        .and_then(|id| facts.by_id(id))
    else {
        return false;
    };
    tombstone.record.kind == Kind::Erasure
        && tombstone.seq < item.seq
        && received.get(&tombstone.seq.0).is_some()
        && received.get(&tombstone.seq.0) == received.get(&item.seq.0)
}
