//! Properties over generated inputs (contract, section 12.4, T26): a
//! vector log cut at a generated seq and folded under a generated seed; a
//! generated write batch after the cut that attaches two of its records
//! and proposes their pair, whose due events, once written, leave none
//! due; and the next item with a generated change, which the fold takes or
//! refuses as its scratch fold does, a refusal changing nothing.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::sync::OnceLock;

use common::{cases, log, shipped};
use pneuma_profile::{
    deterministic_at, period_of, seal, Actor, Content, Data, Kind, LogItem, Record, RunStamp, Seq,
    Subject, SubjectType, Timestamp,
};
use pneuma_state::{Order, State};
use proptest::prelude::*;

/// Every vector log's items: the scripted sessions, then the random logs.
fn logs() -> &'static [Vec<LogItem>] {
    static LOGS: OnceLock<Vec<Vec<LogItem>>> = OnceLock::new();
    LOGS.get_or_init(|| {
        ["sessions.json", "random.json"]
            .into_iter()
            .flat_map(cases)
            .map(|case| log(&case))
            .collect()
    })
}

/// The log at a generated index, and a cut within it: the number of its
/// items folded, at least one.
fn pick(which: usize, cut: usize) -> (&'static [LogItem], usize) {
    let all = logs();
    let items = &all[which % all.len()];
    (items, 1 + cut % items.len())
}

/// Where a generated cut ends: as generated (0), at the end of its write
/// batch (1), or at the end of the next write batch from it on that holds
/// a model's record (2), so with no event of that record logged yet.
fn cut_end(items: &[LogItem], mut n: usize, end: u8) -> usize {
    let model = |i: &LogItem| {
        matches!(
            i.record.kind,
            Kind::Note | Kind::Decision | Kind::Supersession
        )
    };
    if end == 2 {
        if let Some(i) = items[n - 1..].iter().position(model) {
            n += i;
        }
    }
    if end > 0 {
        let t = items[n - 1].received_at;
        while items.get(n).is_some_and(|i| i.received_at == t) {
            n += 1;
        }
    }
    n
}

/// A fold of the first `n` items.
fn folded(mut state: State, items: &[LogItem], n: usize) -> State {
    for item in &items[..n] {
        state.apply(item).unwrap();
    }
    state
}

/// One change to an item: its seq or time moved, its id another item's,
/// its subject another record's or a made-up key, or its `prev` dropped;
/// the record sealed again unless the change is to the id.
fn changed(items: &[LogItem], next: &LogItem, how: u8, by: i64, other: usize) -> LogItem {
    let mut item = next.clone();
    let other = &items[other % items.len()];
    match how % 6 {
        0 => item.seq = Seq(item.seq.0.saturating_add_signed(by)),
        1 => {
            item.received_at = Timestamp {
                secs: item.received_at.secs.saturating_add(by),
                nanos: item.received_at.nanos,
            }
        }
        2 => item.id.clone_from(&other.id),
        3 => item.record.subject.key = other.id.to_string(),
        4 => item.record.subject.key = format!("made-up-{by}"),
        _ => item.record.prev.clear(),
    }
    if how % 6 > 2 {
        if let Ok((id, _)) = seal(&item.record) {
            item.id = id;
        }
    }
    item
}

/// `secs` seconds after `t`.
fn after(t: Timestamp, secs: i64) -> Timestamp {
    Timestamp {
        secs: t.secs + secs,
        nanos: t.nanos,
    }
}

/// Folds the records as the next items, each at the next seq, received at
/// `at`.
fn write(state: &mut State, records: &[Record], at: Timestamp) {
    for record in records {
        let (id, _) = seal(record).unwrap();
        let item = LogItem {
            seq: Seq(state.head().0 + 1),
            received_at: at,
            id,
            record: record.clone(),
        };
        state.apply(&item).unwrap();
    }
}

/// The person's attach of `subject` with `with`, at `at`.
fn attach(subject: &str, with: &str, at: Timestamp) -> Record {
    Record {
        kind: Kind::Act,
        subject: Subject {
            kind: SubjectType::Record,
            key: subject.to_string(),
        },
        actor: Actor::Human {
            id: format!("human:{}", "7a".repeat(16)),
        },
        at: deterministic_at(at, &[]),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("act", Data::text("attach")),
            ("with", Data::set([Data::text(with)])),
        ])),
        data: Data::map(Vec::<(&str, Data)>::new()),
    }
}

/// Plain code's proposal of the pair of `a` and `b`, as the idle pass
/// writes one: read at the last of `items`, chained to the pair's latest
/// link event among them, if any.
fn proposal(items: &[LogItem], a: &str, b: &str) -> Record {
    let key = if a < b {
        format!("{a},{b}")
    } else {
        format!("{b},{a}")
    };
    let head = items.last().unwrap();
    let latest = items
        .iter()
        .rev()
        .find(|i| i.record.kind == Kind::Link && i.record.subject.key == key);
    let ats: Vec<Timestamp> = latest
        .map(|i| pneuma_evidence::time::parse(&i.record.at).unwrap())
        .into_iter()
        .collect();
    Record {
        kind: Kind::Link,
        subject: Subject {
            kind: SubjectType::Pair,
            key,
        },
        actor: Actor::Service,
        at: deterministic_at(head.received_at, &ats),
        prev: latest.map(|i| i.id.clone()).into_iter().collect(),
        content: Content::Inline(Data::map([
            ("state", Data::text("proposed")),
            ("because", Data::set([Data::text("shared-use")])),
        ])),
        data: RunStamp {
            read: head.seq,
            period: period_of(head.received_at),
            rules: Vec::new(),
            engine: false,
            conclusions: Vec::new(),
            model: None,
        }
        .to_data(),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// At a generated seq of any vector log, the fold that keeps its runs
    /// equals the scratch fold, and a generated seeded order gives the
    /// same views, states and due events.
    #[test]
    fn t26_any_cut_folds_alike_in_any_order(which in 0usize..64, cut in 0usize..400, seed in any::<u64>()) {
        let sh = shipped();
        let (items, n) = pick(which, cut);
        let fold = folded(State::new(sh), items, n);
        let scratch = folded(State::scratch(sh), items, n);
        prop_assert!(fold == scratch);
        let arranged = folded(State::arranged(sh, Order::Seeded(seed)), items, n);
        prop_assert_eq!(arranged.records(), fold.records());
        prop_assert_eq!(arranged.made(), fold.made());
        let now = fold.head_period().unwrap();
        prop_assert_eq!(arranged.due_events(now).unwrap(), fold.due_events(now).unwrap());
    }

    /// At a generated seq of any vector log, or the end of its write batch,
    /// or the end of the next write batch with a model's record, a write
    /// batch at the head's time, so in the head's write batch, or a second
    /// later holds, if generated so, the events due at the cut, then the
    /// person's attach of the cut's latest graded record with another one
    /// generated, and plain code's proposal of their pair, which the links
    /// set confirms as a joint use once both have a place. The events due
    /// then, a relink's recount among them, written in one write batch a
    /// generated number of seconds later in the same period, leave none
    /// due (reading 40). The vector logs T18 reads hold five lists with a
    /// recount; here about half the cases make one, after write batches of
    /// every kind, a model's record's own among them.
    #[test]
    fn t26_a_generated_link_s_due_events_once_written_leave_none_due(
        which in 0usize..64,
        cut in 0usize..400,
        end in 0u8..3,
        with in 0usize..64,
        settle in any::<bool>(),
        gap in 0i64..2,
        secs in 1i64..60,
    ) {
        let sh = shipped();
        let (items, n) = pick(which, cut);
        let n = cut_end(items, n, end);
        let mut fold = folded(State::new(sh), items, n);
        let records: Vec<String> = fold.records().iter().map(|v| v.record.clone()).collect();
        prop_assume!(records.len() >= 2);
        let (latest, rest) = records.split_last().unwrap();
        let other = &rest[with % rest.len()];
        let at = after(items[n - 1].received_at, gap);
        if settle {
            let due = fold.due_events(fold.head_period().unwrap()).unwrap();
            write(&mut fold, &due, at);
        }
        write(&mut fold, &[attach(latest, other, at)], at);
        write(&mut fold, &[proposal(&items[..n], latest, other)], at);
        let now = fold.head_period().unwrap();
        let first = fold.due_events(now).unwrap();
        write(&mut fold, &first, after(at, secs));
        prop_assume!(fold.head_period() == Some(now));
        prop_assert!(fold.due_events(now).unwrap().is_empty());
    }

    /// The next item with a generated change is folded or refused as the
    /// scratch fold folds or refuses it, and a refusal leaves the fold as
    /// it was, and then takes the item the log holds there as the scratch
    /// fold does.
    #[test]
    fn t26_a_changed_item_is_taken_or_refused_alike(
        which in 0usize..64,
        cut in 0usize..400,
        how in any::<u8>(),
        by in -3i64..4,
        other in 0usize..400,
    ) {
        let sh = shipped();
        let (items, n) = pick(which, cut);
        prop_assume!(n < items.len());
        let item = changed(items, &items[n], how, by, other);
        let before = folded(State::new(sh), items, n);
        let mut fold = before.clone();
        let mut scratch = folded(State::scratch(sh), items, n);
        let got = fold.apply(&item);
        let want = scratch.apply(&item);
        prop_assert_eq!(got.as_ref().err().map(|r| r.error), want.as_ref().err().map(|r| r.error));
        prop_assert!(fold == scratch);
        if got.is_err() {
            prop_assert!(fold == before);
            // What the refused item left kept is not read for the item the
            // log holds at its seq: the fold takes it as the scratch fold
            // does (reading 52).
            let got = fold.apply(&items[n]);
            let want = scratch.apply(&items[n]);
            prop_assert_eq!(got.err().map(|r| r.error), want.err().map(|r| r.error));
            prop_assert!(fold == scratch);
        }
    }
}
