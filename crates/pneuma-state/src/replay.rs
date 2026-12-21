//! Replay (contract, section 12): an event the fold writes, read again as
//! of the seq its stamp names and compared with the event the fold lists
//! in its place there; and the check of every such event a log holds up to
//! a seq, each against a fold of the log in which every earlier event that
//! differs from its replay is replaced by it, and every `prev` that names a
//! replaced event names its replay, so that one wrong event is one
//! finding.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use pneuma_decide::Shipped;
use pneuma_profile::{
    seal, Conclusion, Data, FactLog, Kind, LogItem, Record, RecordId, RunStamp, Seq, SubjectType,
};

use crate::due::LINEAGE;
use crate::error::{Refusal, StateError};
use crate::log::{inline, text};
use crate::state::State;

#[cfg(test)]
#[path = "replay/tests.rs"]
mod indexed_tests;

/// The field a finding names when the fold lists no event of the written
/// one's kind and subject in its place.
pub const NOTHING_DUE: &str = "nothing-due";

/// What the replay of a written event finds: four of the verifier's codes
/// (foundation 3.3, `pneuma-verify`) and one of the crate's own, in the
/// order of the contract's table (section 12.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mismatch {
    /// A lineage event differs from its replay, or none is due in its
    /// place.
    Grade,
    /// An age event differs from its replay, or none is due in its place.
    Decay,
    /// A lineage event's standing conclusions, the standing set's `demoted`
    /// or `disputed` of its record with their rules, differ from its
    /// replay's.
    Demotion,
    /// A link event differs from its replay: the links set decides its
    /// pair otherwise, or not at all.
    RuleReplay,
    /// The event names a rule set by an id and hash that no shipped set
    /// has, the id and hash as one pair. The check is against the sets the
    /// fold ships with, not the log's rule-set records, so its code is its
    /// own: foundation 3.3's `rule-set-unknown`, a set the log does not
    /// hold, is `pneuma-verify`'s, which reads those records (contract,
    /// reading 45).
    Unshipped,
}

impl Mismatch {
    /// The five, in the order of the contract's table.
    pub const ALL: [Mismatch; 5] = [
        Mismatch::Grade,
        Mismatch::Decay,
        Mismatch::Demotion,
        Mismatch::RuleReplay,
        Mismatch::Unshipped,
    ];

    /// The stable code.
    pub fn code(self) -> &'static str {
        match self {
            Mismatch::Grade => "grade-mismatch",
            Mismatch::Decay => "decay-mismatch",
            Mismatch::Demotion => "demotion-mismatch",
            Mismatch::RuleReplay => "rule-replay-mismatch",
            Mismatch::Unshipped => "rule-set-unshipped",
        }
    }
}

impl fmt::Display for Mismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// A written event its replay does not give: the code, the event's seq,
/// its subject (a record's id, or a pair), the first field that differs
/// (or why the event cannot be replayed), and the rules the finding
/// names: for a demotion or a link, the rules the written and replayed
/// conclusions hold; for an unshipped set, the sets. Ids, seqs, codes and
/// field names only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenFinding {
    /// The code.
    pub finding: Mismatch,
    /// The written event's seq.
    pub seq: Seq,
    /// Its subject's key.
    pub subject: String,
    /// The first field that differs, by its path (`inline.grade`,
    /// `data.conclusions`, `prev`), [`NOTHING_DUE`], or the field that
    /// keeps the event from being replayed (`data`, `data.read`).
    pub field: String,
    /// The rules or sets it names, ascending.
    pub rules: Vec<String>,
}

impl fmt::Display for WrittenFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} at seq {}, {}: {}",
            self.finding, self.seq, self.subject, self.field
        )?;
        if !self.rules.is_empty() {
            write!(f, " ({})", self.rules.join(", "))?;
        }
        Ok(())
    }
}

/// A written event replayed: its seq, the seq its stamp reads at, the
/// event the fold lists in its place as of that seq at that seq's period,
/// if any, and what differs, if anything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replayed {
    /// The written event's seq.
    pub seq: Seq,
    /// The seq its stamp reads at, or 0 when it has no stamp.
    pub read: Seq,
    /// The event the fold lists in its place.
    pub event: Option<Record>,
    /// What differs, or none when the written event is its replay.
    pub finding: Option<WrittenFinding>,
}

/// Replays one event against the log before it: folds the log up to the
/// seq its stamp reads at, lists the events due there at that seq's
/// period, and compares the event with the one of its kind and subject in
/// its place among them. None for an event the fold does not write: the
/// fold writes grade events, and link events whose stamps name a rule set
/// (contract, reading 41). Refused when the event does not seal to its
/// id, or the fold refuses an item of the log up to the read seq.
pub fn replay(
    log: &dyn FactLog,
    event: &LogItem,
    shipped: &'static Shipped,
) -> Result<Option<Replayed>, Refusal> {
    let seq = event.seq.0;
    let Some(stamp) = run_event(&event.record) else {
        return Ok(None);
    };
    if !seal(&event.record).is_ok_and(|(id, _)| id == event.id) {
        return Err(Refusal::at(
            StateError::BadRecord,
            seq,
            "the event does not seal to its id",
        ));
    }
    let due;
    let replayed = match read_seq(stamp.as_ref(), seq) {
        Err(field) => Err(field),
        Ok(read) => {
            let state = State::as_of(log, Seq(read), shipped)?;
            match state.head_period() {
                Some(now) if state.head().0 == read => {
                    due = state.due_events(now)?;
                    let earlier = log.upto(Seq(seq - 1)).iter().map(|i| (i, stamp_read(i)));
                    let k = place(earlier, &event.record, read);
                    Ok(counterpart(&due, &event.record, k))
                }
                _ => Err("data.read"),
            }
        }
    };
    let judge = Judge {
        shipped,
        without: None,
    };
    Ok(Some(Replayed {
        seq: event.seq,
        read: stamp.as_ref().map_or(Seq(0), |s| s.read),
        event: replayed.ok().flatten().cloned(),
        finding: judge.finding(seq, &event.record, stamp.as_ref(), replayed),
    }))
}

/// Every finding of the events the fold writes in a log up to seq `at`,
/// in log order. Each is replayed as [`replay`] does, against a fold of
/// the log in which every earlier event that differs from its replay is
/// replaced by it, and every `prev` that names a replaced event names its
/// replay; so a wrong event is one finding, and the events written after
/// it, from the right state and chained to it, are none. Where the log
/// holds later the record an event would be folded as, the event is
/// folded as written, by its own id, since a fold holds a record once.
/// Refused when the fold refuses an item.
pub fn verify_written(
    log: &dyn FactLog,
    at: Seq,
    shipped: &'static Shipped,
) -> Result<Vec<WrittenFinding>, Refusal> {
    written(
        log,
        at,
        &Judge {
            shipped,
            without: None,
        },
    )
    .map(|replay| replay.findings)
}

/// Fold the logged items and verify their written events. When replay
/// applies the exact logged items, its fold also serves as the original
/// fold. Otherwise check the original separately, giving its refusals
/// precedence over any replay refusal.
pub fn fold_and_verify_written(
    log: &dyn FactLog,
    at: Seq,
    shipped: &'static Shipped,
) -> Result<(State, Vec<WrittenFinding>), Refusal> {
    match written(
        log,
        at,
        &Judge {
            shipped,
            without: None,
        },
    ) {
        Ok(replay) if replay.as_logged => Ok((replay.state, replay.findings)),
        replay => {
            let state = State::as_of(log, at, shipped)?;
            Ok((state, replay?.findings))
        }
    }
}

/// [`verify_written`] with one check left out: the removal seam
/// (section 12.2). An event that check would find is compared as if it
/// did not exist: a set it does not know is a difference of `data.rules`,
/// a standing conclusion a grade's difference, and the other three find
/// nothing.
pub fn verify_written_without(
    log: &dyn FactLog,
    at: Seq,
    shipped: &'static Shipped,
    check: Mismatch,
) -> Result<Vec<WrittenFinding>, Refusal> {
    written(
        log,
        at,
        &Judge {
            shipped,
            without: Some(check),
        },
    )
    .map(|replay| replay.findings)
}

struct WrittenReplay {
    state: State,
    findings: Vec<WrittenFinding>,
    as_logged: bool,
}

fn written(log: &dyn FactLog, at: Seq, judge: &Judge) -> Result<WrittenReplay, Refusal> {
    written_indexed(log, at, judge, &mut EarlierEvents::default())
}

fn written_indexed(
    log: &dyn FactLog,
    at: Seq,
    judge: &Judge,
    index: &mut EarlierEvents,
) -> Result<WrittenReplay, Refusal> {
    let items = log.upto(at);
    let runs: Vec<Option<Option<RunStamp>>> = items.iter().map(|i| run_event(&i.record)).collect();
    let reads: BTreeMap<u64, u64> = items
        .iter()
        .zip(&runs)
        .filter_map(|(item, run)| Some((run.as_ref()?.as_ref()?.read.0, item.seq.0)))
        .collect();
    // The ids of the items after the one being folded.
    let mut later: BTreeSet<&RecordId> = items.iter().map(|i| &i.id).collect();
    let mut fold = State::new(judge.shipped);
    // Each item folded as another record, by its logged id: a later
    // `prev` that names it names the record folded instead.
    let mut renamed: BTreeMap<RecordId, RecordId> = BTreeMap::new();
    let mut out = Vec::new();
    let mut as_logged = true;
    for (item, run) in items.iter().zip(&runs) {
        let seq = item.seq.0;
        later.remove(&item.id);
        // Folded as itself now, an item's id names it again.
        renamed.remove(&item.id);
        let logged = chained(&item.record, &renamed);
        let mut folded = logged.clone();
        if let Some(stamp) = run {
            let replayed = match read_seq(stamp.as_ref(), seq) {
                Ok(read) => Ok(index.next(read, &item.record)),
                Err(field) => {
                    // Even an earlier event with an invalid forward read
                    // occupies a place for later events at that read.
                    if let Some(stamp) = stamp {
                        index.next(stamp.read.0, &item.record);
                    }
                    Err(field)
                }
            };
            if let Ok(Some(r)) = replayed {
                folded = r.clone();
            }
            out.extend(judge.finding(seq, &logged, stamp.as_ref(), replayed));
            if let Some(stamp) = stamp {
                if reads.get(&stamp.read.0) == Some(&seq) {
                    index.due.remove(&stamp.read.0);
                }
            }
        }
        let mut id = if folded == item.record {
            item.id.clone()
        } else {
            sealed(&folded, seq)?
        };
        if later.contains(&id) {
            // The log holds the record folded instead later, and a fold
            // holds a record once: the event is folded as written, by its
            // own id, which no item before it was folded as, and a `prev`
            // that names that record before it is logged names the event
            // (reading 44).
            renamed.insert(id, item.id.clone());
            folded = item.record.clone();
            id = item.id.clone();
        }
        if id != item.id {
            renamed.insert(item.id.clone(), id.clone());
        }
        as_logged &= id == item.id && folded == item.record;
        fold.apply(&LogItem {
            seq: item.seq,
            received_at: item.received_at,
            id,
            record: folded,
        })?;
        if reads.contains_key(&seq) {
            if let Some(now) = fold.head_period() {
                let events = fold.due_events(now)?;
                if reads.get(&seq).is_some_and(|last| *last > seq) {
                    index.remember(seq, events);
                }
            }
        }
    }
    Ok(WrittenReplay {
        state: fold,
        findings: out,
        as_logged,
    })
}

type EventKey = (Kind, SubjectType, String);

fn event_key(event: &Record) -> EventKey {
    (event.kind, event.subject.kind, event.subject.key.clone())
}

#[derive(Default)]
struct DueEvents {
    events: Vec<Record>,
    written: usize,
}

/// Due events at each requested read seq, grouped in their original order
/// by kind and full subject. For each group, keep the ordinal of the next
/// written event, including earlier mismatches.
#[derive(Default)]
struct EarlierEvents {
    due: BTreeMap<u64, BTreeMap<EventKey, DueEvents>>,
    #[cfg(test)]
    work: usize,
}

impl EarlierEvents {
    fn remember(&mut self, seq: u64, events: Vec<Record>) {
        let groups = self.due.entry(seq).or_default();
        for event in events {
            #[cfg(test)]
            {
                self.work += 1;
            }
            groups
                .entry(event_key(&event))
                .or_default()
                .events
                .push(event);
        }
    }

    fn next(&mut self, read: u64, written: &Record) -> Option<&Record> {
        #[cfg(test)]
        {
            self.work += 1;
        }
        let group = self
            .due
            .entry(read)
            .or_default()
            .entry(event_key(written))
            .or_default();
        let ordinal = group.written;
        group.written += 1;
        group.events.get(ordinal)
    }
}

/// A record whose `prev` names, for each item folded as another record,
/// that record instead.
fn chained(rec: &Record, renamed: &BTreeMap<RecordId, RecordId>) -> Record {
    let mut out = rec.clone();
    for p in &mut out.prev {
        if let Some(to) = renamed.get(p) {
            p.clone_from(to);
        }
    }
    out
}

/// The id of a record the replay folds in place of a logged one; a record
/// that does not seal is a run that failed, which no due event is.
fn sealed(rec: &Record, seq: u64) -> Result<RecordId, Refusal> {
    seal(rec).map(|(id, _)| id).map_err(|e| {
        Refusal::at(
            StateError::RunFailed,
            seq,
            format!("a replayed event does not seal: {}", e.code()),
        )
    })
}

/// The stamp of an event the fold writes, if it reads as one: every grade
/// event is the fold's, and a link event whose stamp names any rule set,
/// whichever set, id or hash it names, so a link stamped with a set the
/// fold does not ship is checked, not passed over. None for any other
/// record: a link proposal, which the idle pass writes, or a link whose
/// stamp names no set (contract, reading 41).
fn run_event(rec: &Record) -> Option<Option<RunStamp>> {
    match rec.kind {
        Kind::Grade => Some(RunStamp::from_data(&rec.data)),
        Kind::Link => RunStamp::from_data(&rec.data)
            .filter(|stamp| !stamp.rules.is_empty())
            .map(Some),
        _ => None,
    }
}

/// The seq an item's stamp reads at, when the fold writes it and its stamp
/// reads.
fn stamp_read(item: &LogItem) -> Option<u64> {
    run_event(&item.record).flatten().map(|s| s.read.0)
}

/// The seq an event at `seq` is replayed at: its stamp's, which must be
/// before it; or the field that keeps it from being replayed.
fn read_seq(stamp: Option<&RunStamp>, seq: u64) -> Result<u64, &'static str> {
    let read = stamp.ok_or("data")?.read.0;
    if read == 0 || read >= seq {
        return Err("data.read");
    }
    Ok(read)
}

/// An event's place among the earlier events of its kind and subject whose
/// stamps read at the same seq: the writer writes the events due at a seq
/// in the order it lists them.
fn place<'a>(
    earlier: impl Iterator<Item = (&'a LogItem, Option<u64>)>,
    rec: &Record,
    read: u64,
) -> usize {
    earlier
        .filter(|(i, r)| {
            *r == Some(read) && i.record.kind == rec.kind && i.record.subject == rec.subject
        })
        .count()
}

/// The due event of a written one's kind and subject at its place.
fn counterpart<'d>(due: &'d [Record], rec: &Record, place: usize) -> Option<&'d Record> {
    due.iter()
        .filter(|e| e.kind == rec.kind && e.subject == rec.subject)
        .nth(place)
}

/// The checks a replay runs, one left out by the removal seam.
struct Judge {
    shipped: &'static Shipped,
    without: Option<Mismatch>,
}

impl Judge {
    fn on(&self, check: Mismatch) -> bool {
        self.without != Some(check)
    }

    /// What a written event at `seq` gives against its replay: the event
    /// the fold lists in its place, none, or the field that keeps it from
    /// being replayed.
    fn finding(
        &self,
        seq: u64,
        written: &Record,
        stamp: Option<&RunStamp>,
        replayed: Result<Option<&Record>, &str>,
    ) -> Option<WrittenFinding> {
        let found = |finding: Mismatch, field: &str, rules: Vec<String>| WrittenFinding {
            finding,
            seq: Seq(seq),
            subject: written.subject.key.clone(),
            field: field.to_string(),
            rules,
        };
        if let Some(st) = stamp.filter(|_| self.on(Mismatch::Unshipped)) {
            let sets = self.shipped.sets();
            let unknown: BTreeSet<String> = st
                .rules
                .iter()
                .filter(|r| !sets.iter().any(|c| c.id() == r.set && c.hash() == r.hash))
                .map(|r| r.set.clone())
                .collect();
            if !unknown.is_empty() {
                return Some(found(
                    Mismatch::Unshipped,
                    "data.rules",
                    unknown.into_iter().collect(),
                ));
            }
        }
        let (field, model) = match replayed {
            Ok(Some(r)) if r == written => return None,
            Ok(Some(r)) => (difference(written, r), r),
            Ok(None) => (NOTHING_DUE.to_string(), written),
            Err(field) => (field.to_string(), written),
        };
        let name = text(inline(model), "event").unwrap_or_default();
        let finding = if model.kind == Kind::Link {
            Mismatch::RuleReplay
        } else if !LINEAGE.contains(&name) {
            Mismatch::Decay
        } else if standing(written) != standing(model) && self.on(Mismatch::Demotion) {
            Mismatch::Demotion
        } else {
            Mismatch::Grade
        };
        if !self.on(finding) {
            return None;
        }
        let rules = if matches!(finding, Mismatch::Demotion | Mismatch::RuleReplay) {
            [written, model]
                .into_iter()
                .flat_map(standing)
                .flat_map(|c| c.rules)
                .collect::<BTreeSet<String>>()
                .into_iter()
                .collect()
        } else {
            Vec::new()
        };
        Some(found(finding, &field, rules))
    }
}

/// The conclusions an event's stamp keeps: for a lineage event, the
/// standing set's `demoted` and `disputed` of its record; for a link
/// event, the links set's decision of its pair.
fn standing(rec: &Record) -> Vec<Conclusion> {
    RunStamp::from_data(&rec.data)
        .map(|s| s.conclusions)
        .unwrap_or_default()
}

/// The order a difference is named in: a grade event's inputs before what
/// they give, so a finding names the factor that moved its grade; then
/// any other member by name.
const FIRST: [&str; 9] = [
    "counts", "product", "counted", "capped", "grade", "ticks", "event", "state", "because",
];

/// The first field two events differ at: the inline content's, then the
/// profile data's, each by its path, then `prev`, then `at`; else the
/// actor, the only field left that a counterpart of one kind and subject
/// can differ in.
fn difference(written: &Record, replayed: &Record) -> String {
    data_difference(inline(written), inline(replayed), "inline")
        .or_else(|| data_difference(&written.data, &replayed.data, "data"))
        .unwrap_or_else(|| {
            if written.prev != replayed.prev {
                "prev".to_string()
            } else if written.at != replayed.at {
                "at".to_string()
            } else {
                "actor".to_string()
            }
        })
}

/// The path of the first member two values differ at, within an object in
/// [`FIRST`]'s order and then by name; a list or a string differs as a
/// whole.
fn data_difference(a: &Data, b: &Data, at: &str) -> Option<String> {
    if a == b {
        return None;
    }
    if let (Data::Map(x), Data::Map(y)) = (a, b) {
        let names: BTreeSet<(usize, &String)> = x
            .keys()
            .chain(y.keys())
            .map(|n| {
                let rank = FIRST.iter().position(|f| f == n).unwrap_or(FIRST.len());
                (rank, n)
            })
            .collect();
        for (_, name) in names {
            let here = format!("{at}.{name}");
            match (x.get(name), y.get(name)) {
                (Some(p), Some(q)) => {
                    if let Some(d) = data_difference(p, q, &here) {
                        return Some(d);
                    }
                }
                _ => return Some(here),
            }
        }
    }
    Some(at.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_difference_names_the_first_member_by_its_path() {
        let a = Data::map([
            ("counts", Data::map([("adaptation", Data::text("1"))])),
            ("grade", Data::text("thin")),
        ]);
        let b = Data::map([
            ("counts", Data::map([("adaptation", Data::text("2"))])),
            ("grade", Data::text("established")),
        ]);
        assert_eq!(data_difference(&a, &a, "inline"), None);
        assert_eq!(
            data_difference(&a, &b, "inline").as_deref(),
            Some("inline.counts.adaptation")
        );
        let c = Data::map([("grade", Data::text("thin"))]);
        assert_eq!(
            data_difference(&a, &c, "inline").as_deref(),
            Some("inline.counts")
        );
        assert_eq!(
            data_difference(&c, &a, "inline").as_deref(),
            Some("inline.counts")
        );
        // A grade event's inputs before what they give, though `capped`
        // and `counted` come first by name; any other member after.
        let g = |linked: &str, grade: &str, other: &str| {
            Data::map([
                ("aside", Data::text(other)),
                ("capped", Data::text(grade)),
                ("counted", Data::text(grade)),
                ("counts", Data::map([("linked", Data::text(linked))])),
                ("ticks", Data::text(other)),
            ])
        };
        assert_eq!(
            data_difference(&g("2", "thin", "0"), &g("3", "established", "1"), "inline").as_deref(),
            Some("inline.counts.linked")
        );
        assert_eq!(
            data_difference(&g("2", "thin", "0"), &g("2", "established", "1"), "inline").as_deref(),
            Some("inline.counted")
        );
        assert_eq!(
            data_difference(&g("2", "thin", "0"), &g("2", "thin", "1"), "inline").as_deref(),
            Some("inline.ticks")
        );
        let l = |items: &[&str]| Data::List(items.iter().map(|s| Data::text(*s)).collect());
        assert_eq!(
            data_difference(&l(&["x", "y"]), &l(&["x"]), "data.rules").as_deref(),
            Some("data.rules")
        );
        assert_eq!(
            data_difference(&Data::text("1"), &l(&["1"]), "data.read").as_deref(),
            Some("data.read")
        );
    }

    #[test]
    fn a_read_seq_is_before_its_event() {
        let stamp = |read| RunStamp {
            read: Seq(read),
            period: pneuma_profile::Period(1),
            rules: Vec::new(),
            engine: false,
            conclusions: Vec::new(),
            model: None,
        };
        assert_eq!(read_seq(None, 5), Err("data"));
        assert_eq!(read_seq(Some(&stamp(0)), 5), Err("data.read"));
        assert_eq!(read_seq(Some(&stamp(5)), 5), Err("data.read"));
        assert_eq!(read_seq(Some(&stamp(6)), 5), Err("data.read"));
        assert_eq!(read_seq(Some(&stamp(4)), 5), Ok(4));
        assert_eq!(read_seq(Some(&stamp(1)), 5), Ok(1));
    }

    #[test]
    fn each_code_is_the_tables() {
        let codes: Vec<&str> = Mismatch::ALL.iter().map(|m| m.code()).collect();
        assert_eq!(
            codes,
            [
                "grade-mismatch",
                "decay-mismatch",
                "demotion-mismatch",
                "rule-replay-mismatch",
                "rule-set-unshipped"
            ]
        );
        for m in Mismatch::ALL {
            assert_eq!(m.to_string(), m.code());
        }
    }
}
