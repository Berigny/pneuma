//! Properties over generated inputs (contract, section 12.4, T26): a
//! vector log cut at a generated seq and folded under a generated seed;
//! the events due there, which once written leave none due; and the next
//! item with a generated change, which the fold takes or refuses as its
//! scratch fold does, a refusal changing nothing.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::sync::OnceLock;

use common::{cases, log, shipped};
use pneuma_profile::{seal, LogItem, Seq, Timestamp};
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

    /// At a generated seq of any vector log, the events due, written in one
    /// write batch a generated number of seconds later in the same period,
    /// leave none due: a second `due_events` is empty (reading 40).
    #[test]
    fn t26_any_cut_s_due_events_once_written_leave_none_due(
        which in 0usize..64,
        cut in 0usize..400,
        secs in 1i64..60,
    ) {
        let sh = shipped();
        let (items, n) = pick(which, cut);
        let mut fold = folded(State::new(sh), items, n);
        let now = fold.head_period().unwrap();
        let first = fold.due_events(now).unwrap();
        let last = items[n - 1].received_at;
        let at = Timestamp { secs: last.secs + secs, nanos: last.nanos };
        for e in &first {
            let (id, _) = seal(e).unwrap();
            let item = LogItem { seq: Seq(fold.head().0 + 1), received_at: at, id, record: e.clone() };
            fold.apply(&item).unwrap();
        }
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
