//! F3.6's properties of the fold over every vector log (contract,
//! section 12.4): the fold one item at a time equals the fold from scratch
//! at every seq (T17); the events due at a seq, once written, are not due
//! again (T18); and a fold that hands the shipped sets every batch's items
//! in another order, each at its fixed seq, gives the same views, states
//! and due events (T19).

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeSet;

use common::{cases, fact_log, log, name, shipped};
use pneuma_profile::{seal, Content, Kind, LogItem, Period, Record, Seq, Timestamp};
use pneuma_state::{Order, State, StateError};

/// Every vector log: the scripted sessions, then the random logs.
fn every_log() -> Vec<(String, Vec<LogItem>)> {
    let mut all = cases("sessions.json");
    all.extend(cases("random.json"));
    all.iter().map(|c| (name(c).to_string(), log(c))).collect()
}

/// The events as sealed, byte for byte.
fn bytes(events: &[Record]) -> Vec<Vec<u8>> {
    events.iter().map(|e| seal(e).unwrap().1).collect()
}

/// The events due at the head, read in its period.
fn due(state: &State) -> Vec<Record> {
    state.due_events(state.head_period().unwrap()).unwrap()
}

/// A second after `t`, as the vectors' writer writes each batch of due
/// events.
fn later(t: Timestamp) -> Timestamp {
    Timestamp {
        secs: t.secs + 1,
        nanos: t.nanos,
    }
}

/// Writes the events as one write batch received at `at`, each at the next
/// seq, as the writer does, and gives the items.
fn write(state: &mut State, events: &[Record], at: Timestamp) -> Vec<LogItem> {
    let mut out = Vec::new();
    for e in events {
        let (id, _) = seal(e).unwrap();
        let item = LogItem {
            seq: Seq(state.head().0 + 1),
            received_at: at,
            id,
            record: e.clone(),
        };
        state.apply(&item).unwrap();
        out.push(item);
    }
    out
}

fn inline(r: &Record) -> Option<&pneuma_profile::Data> {
    match &r.content {
        Content::Inline(d) => Some(d),
        _ => None,
    }
}

// --- T17: incremental equals scratch

/// One vector log's T17: at every seq, the fold one item at a time, which
/// keeps its runs, was asked for its due events at each seq and refused
/// the item again, equals the scratch fold, which derives each seq from
/// the log alone and keeps no run, and both list the same due events,
/// byte for byte; at the halfway seq and the last, it equals `as_of` too.
/// Gives the batches whose runs the fold keeps, by set; the scratch fold
/// keeps none.
fn incremental_equals_scratch(name: &str, items: &[LogItem]) -> [usize; 3] {
    let sh = shipped();
    let log = fact_log(items);
    let mut fold = State::new(sh);
    let mut scratch = State::scratch(sh);
    let mut built = [0; 2];
    for (i, item) in items.iter().enumerate() {
        let here = format!("{name} seq {}", item.seq.0);
        fold.apply(item).unwrap();
        // The fold one item at a time keeps each write batch's evidence and
        // each record's place whole, so an item builds at most one evidence
        // batch, its own write batch's, and one place batch, of the record
        // it names (reading 52).
        let now = fold.runs_built();
        assert!(now.iter().all(|&b| b <= 1), "{here}: {now:?}");
        let due_here = bytes(&due(&fold));
        // The same item again is refused and changes nothing.
        assert_eq!(
            fold.apply(item).unwrap_err().error,
            StateError::SeqOrder,
            "{here}"
        );
        scratch.apply(item).unwrap();
        for (b, (f, s)) in built.iter_mut().zip(now.iter().zip(scratch.runs_built())) {
            *b += s - f;
        }
        assert!(fold == scratch, "{here}");
        assert_eq!(due_here, bytes(&due(&scratch)), "{here}");
        if i + 1 == items.len() / 2 || i + 1 == items.len() {
            assert!(fold == State::as_of(&log, item.seq, sh).unwrap(), "{here}");
        }
    }
    assert_eq!(scratch.runs_kept(), [0, 0, 0], "{name}");
    // The scratch fold builds every batch at every seq, so a log with more
    // than one record placed or one write batch with evidence builds more.
    if items.len() > 20 {
        assert!(built.iter().all(|&b| b > 0), "{name}: {built:?}");
    }
    fold.runs_kept()
}

#[test]
fn t17_incremental_equals_scratch_at_every_seq_of_every_session() {
    let all = cases("sessions.json");
    assert!(all.len() >= 25);
    let mut kept = [0; 3];
    for case in &all {
        let got = incremental_equals_scratch(name(case), &log(case));
        for (k, g) in kept.iter_mut().zip(got) {
            *k += g;
        }
    }
    // The fold keeps the runs of each set, place, evidence and standing.
    assert!(kept.iter().all(|&k| k > 0), "{kept:?}");
}

#[test]
fn t17_incremental_equals_scratch_at_every_seq_of_every_random_log() {
    let all = cases("random.json");
    assert_eq!(all.len(), 10);
    for case in &all {
        incremental_equals_scratch(name(case), &log(case));
    }
}

/// A log's items without its grade events, each at the next seq: so a
/// write batch with graded records can follow another with no batch of
/// grade events between them.
fn without_grades(items: &[LogItem]) -> Vec<LogItem> {
    items
        .iter()
        .filter(|i| i.record.kind != Kind::Grade)
        .zip(1..)
        .map(|(i, seq)| LogItem {
            seq: Seq(seq),
            ..i.clone()
        })
        .collect()
}

#[test]
fn t17_incremental_equals_scratch_with_write_batches_back_to_back() {
    // The vectors' writer writes the events due after each write batch, so
    // in its logs a batch of grade events lies between any two with graded
    // records. Without them, each session's batches follow each other.
    let mut back_to_back = 0;
    for case in &cases("sessions.json") {
        let items = without_grades(&log(case));
        incremental_equals_scratch(name(case), &items);
        // The write batches with a graded record, each one that follows
        // another counted.
        let state = State::as_of(&fact_log(&items), Seq(items.len() as u64), shipped()).unwrap();
        let graded: BTreeSet<&str> = state.records().iter().map(|v| v.record.as_str()).collect();
        let batches = items.chunk_by(|a, b| a.received_at == b.received_at);
        let holds: Vec<bool> = batches
            .map(|b| b.iter().any(|i| graded.contains(i.id.as_str())))
            .collect();
        back_to_back += holds.windows(2).filter(|w| w[0] && w[1]).count();
    }
    // 113 write batches with a graded record follow another such batch.
    assert_eq!(back_to_back, 113);
}

#[test]
fn t17_a_refused_item_leaves_the_fold_of_the_log_without_it() {
    let sh = shipped();
    for case in &cases("refused.json") {
        let name = name(case);
        if case["input"].get("now").is_some() {
            continue;
        }
        let items = log(case);
        let (last, before) = items.split_last().unwrap();
        let mut fold = State::new(sh);
        for item in before {
            fold.apply(item).unwrap();
        }
        assert!(fold.apply(last).is_err(), "{name}");
        let without = State::as_of(&fact_log(before), fold.head(), sh).unwrap();
        assert!(fold == without, "{name}");
    }
}

#[test]
fn t17_a_refused_item_s_batch_is_not_kept_for_the_item_logged_at_its_seq() {
    let sh = shipped();
    let items = log(&common::session("H2-design-example"));
    // Seqs 20 to 25 are one write batch: at 23 the check that the turn at
    // seq 21 quotes the turn at seq 9, whose stored default is at 11, and
    // at 24 the check that the quote is verified, which the quote's
    // evidence reads.
    let at = 23;
    assert_eq!(items[at].seq, Seq(24));
    assert_eq!(items[at].received_at, items[19].received_at);
    assert_eq!(items[at].record.kind, Kind::Check);
    assert_eq!(items[10].record.subject.key, items[8].id.to_string());
    // A model's claim for the turn at seq 9 that names no place, in the
    // same write batch: its evidence is run, then the place set's builder
    // refuses the claim.
    let claim = common::record(&serde_json::json!({
        "kind": "place-claim",
        "subject": {"type": "record", "key": items[8].id.to_string()},
        "actor": {
            "kind": "agent",
            "id": format!("agent:{}", "5e".repeat(16)),
            "on_behalf_of": format!("human:{}", "7a".repeat(16)),
        },
        "at": "2026-12-05T09:00:08.000Z",
        "prev": [],
        "content": {"inline": {"address": [], "also": []}},
        "data": {},
    }));
    let (id, _) = seal(&claim).unwrap();
    let refused = LogItem {
        seq: Seq(24),
        received_at: items[at].received_at,
        id,
        record: claim,
    };
    let mut fold = State::new(sh);
    let mut scratch = State::scratch(sh);
    for item in &items[..at] {
        fold.apply(item).unwrap();
        scratch.apply(item).unwrap();
    }
    let before = fold.clone();
    assert_eq!(
        fold.apply(&refused).map_err(|r| r.error),
        Err(StateError::RefusedBatch)
    );
    assert!(fold == before);
    // The check at seq 24 joins the same write batch, at the same seqs as
    // the refused claim: the batch's evidence kept from the refused fold
    // is not read for it (reading 52).
    for item in &items[at..] {
        let here = format!("seq {}", item.seq.0);
        fold.apply(item).unwrap();
        scratch.apply(item).unwrap();
        assert!(fold == scratch, "{here}");
    }
}

#[test]
fn t17_folds_differ_by_their_items_and_seams() {
    let sh = shipped();
    let items = log(&common::session("H1-spine"));
    let at = |n: usize| State::as_of(&fact_log(&items), items[n].seq, sh).unwrap();
    assert!(at(3) == at(3));
    assert!(at(3) != at(4));
    assert!(State::new(sh) == State::new(sh));
    assert!(State::new(sh) != State::arranged(sh, Order::Reversed));
    assert!(State::arranged(sh, Order::Seeded(1)) != State::arranged(sh, Order::Seeded(2)));
    assert!(State::new(sh) != State::without(sh, pneuma_state::Counted::ALL[0]));
    // The same items in a fold under another seam: equal views, unequal
    // folds.
    let mut arranged = State::arranged(sh, Order::Reversed);
    for item in &items[..4] {
        arranged.apply(item).unwrap();
    }
    assert_eq!(arranged.records(), at(3).records());
    assert!(arranged != at(3));
}

// --- T18: a second due_events is empty

/// The seqs, by log, whose due events hold a relink's recount: a lineage
/// event, after the link events, of a record a link event of the same
/// list regrades, read at the head as the rest (reading 40).
const RECOUNTS: [(&str, u64); 5] = [
    ("H26-link-retired", 20),
    ("H27-joint-use", 13),
    ("H46-self-attach", 14),
    ("H49-note-linked-in-its-batch", 29),
    ("H49-note-linked-in-its-batch", 30),
];

#[test]
fn t18_events_due_at_a_seq_once_written_are_not_due_again() {
    let sh = shipped();
    let mut seqs = 0;
    let mut recounts = Vec::new();
    for (name, items) in every_log() {
        let mut fold = State::new(sh);
        for item in &items {
            fold.apply(item).unwrap();
            let now = fold.head_period().unwrap();
            let first = due(&fold);
            // The same seq, period and sets: the same events, byte for byte.
            assert_eq!(bytes(&first), bytes(&due(&fold)), "{name}");
            if first.is_empty() {
                continue;
            }
            seqs += 1;
            let here = format!("{name} seq {}", item.seq.0);
            // Every event reads at the head, the recount too.
            for e in &first {
                let stamp = pneuma_profile::RunStamp::from_data(&e.data).unwrap();
                assert_eq!((stamp.read, stamp.period), (fold.head(), now), "{here}");
            }
            if let Some(i) = first.iter().position(|e| e.kind == Kind::Link) {
                let linked: BTreeSet<&str> = first
                    .iter()
                    .filter(|e| e.kind == Kind::Link)
                    .flat_map(|e| e.subject.key.split(','))
                    .collect();
                let after = &first[i..];
                let recount: Vec<&Record> =
                    after.iter().filter(|e| e.kind == Kind::Grade).collect();
                for e in &recount {
                    assert!(linked.contains(e.subject.key.as_str()), "{here}");
                    let event = inline(e)
                        .and_then(|d| d.get("event"))
                        .and_then(|d| d.as_text());
                    assert!(event.is_some(), "{here}");
                }
                if !recount.is_empty() {
                    recounts.push((name.clone(), item.seq.0));
                }
            }
            let mut pass = fold.clone();
            let at = later(item.received_at);
            let written = write(&mut pass, &first, at);
            assert_eq!(pass.head_period(), Some(now), "{here}: one period");
            // Written again, each is the log's already: a pass at the same
            // seq, period and sets writes nothing new.
            for w in &written {
                let again = LogItem {
                    seq: Seq(pass.head().0 + 1),
                    ..w.clone()
                };
                let refusal = pass.clone().apply(&again).unwrap_err();
                assert_eq!(refusal.error, StateError::BadRecord, "{here}");
            }
            // Once written, in one write batch, nothing is due: not the
            // first list again, nor a recount its own link events make.
            assert!(due(&pass).is_empty(), "{here}: due after the list");
        }
    }
    assert_eq!(seqs, 1394);
    let want: Vec<(String, u64)> = RECOUNTS
        .iter()
        .map(|(n, s)| ((*n).to_string(), *s))
        .collect();
    assert_eq!(recounts, want);
}

#[test]
fn t18_a_list_after_its_record_s_own_events_in_its_write_batch_lifts_the_cap() {
    let sh = shipped();
    let items = log(&common::session("H49-note-linked-in-its-batch"));
    // Seqs 20 to 29 are one write batch: a model's note N at 20, its three
    // verified quotes of U1, U2 and U3, its stored default, at 28 the
    // person's attach of N with U1 (seq 3), and at 29 the proposal of the
    // pair. The writer logs the events due after the batch.
    let (note, u1, proposal) = (&items[19], &items[2], &items[28]);
    assert_eq!(
        (note.record.kind, u1.record.kind, proposal.record.kind),
        (Kind::Note, Kind::Turn, Kind::Link)
    );
    assert_eq!(note.received_at, proposal.received_at);
    // Here N's `written`, due at 28, is logged in N's own write batch
    // ahead of the proposal, as the writer never logs it.
    let mut fold = State::as_of(&fact_log(&items[..28]), Seq(28), sh).unwrap();
    let written = due(&fold);
    write(&mut fold, &written, note.received_at);
    let proposed = [proposal.record.clone()];
    write(&mut fold, &proposed, note.received_at);
    assert_eq!(fold.head(), Seq(30));
    // The list due at the proposal is folded in a write batch of its own,
    // after N's, so its link is an item after N's write batch, which lifts
    // N's cap, and N's promotion is listed with it (sections 4.5 and 7.4).
    let list = due(&fold);
    let got: Vec<(Kind, &str, Option<&str>)> = list
        .iter()
        .map(|e| {
            let named = inline(e)
                .and_then(|d| d.get("event").or_else(|| d.get("state")))
                .and_then(|d| d.as_text());
            (e.kind, e.subject.key.as_str(), named)
        })
        .collect();
    let pair = proposal.record.subject.key.as_str();
    assert_eq!(
        got,
        [
            (Kind::Link, pair, Some("confirmed")),
            (Kind::Grade, u1.id.as_str(), Some("promoted")),
            (Kind::Grade, note.id.as_str(), Some("promoted")),
        ]
    );
    // Once the list is written, in one write batch, nothing is due.
    write(&mut fold, &list, later(note.received_at));
    assert!(due(&fold).is_empty());
}

#[test]
fn t18_due_events_at_another_period_are_refused() {
    let sh = shipped();
    let items = log(&common::session("H1-spine"));
    let fold = State::as_of(&fact_log(&items), items[5].seq, sh).unwrap();
    let now = fold.head_period().unwrap();
    for other in [Period(now.0 - 1), Period(now.0 + 1)] {
        assert_eq!(
            fold.due_events(other).unwrap_err().error,
            StateError::BadPeriod
        );
    }
}

// --- T19: shuffle of batch items at fixed seqs

/// One vector log folded in log order and under `order`, which hands the
/// shipped sets every batch's lists and members in another order: at every
/// seq, the same views, states and due events, byte for byte.
fn arranged_equals(name: &str, items: &[LogItem], order: Order) {
    let sh = shipped();
    let mut plain = State::new(sh);
    let mut arranged = State::arranged(sh, order);
    for item in items {
        plain.apply(item).unwrap();
        arranged.apply(item).unwrap();
        let here = format!("{name} seq {} under {order:?}", item.seq.0);
        assert_eq!(arranged.records(), plain.records(), "{here}");
        assert_eq!(arranged.made(), plain.made(), "{here}");
        assert_eq!(bytes(&due(&arranged)), bytes(&due(&plain)), "{here}");
    }
}

fn shuffle(orders: &[Order]) {
    for (name, items) in every_log() {
        for order in orders {
            arranged_equals(&name, &items, *order);
        }
    }
}

#[test]
fn t19_every_batch_reversed_gives_the_same_fold() {
    shuffle(&[Order::Reversed]);
}

#[test]
fn t19_every_batch_in_seeded_orders_gives_the_same_fold() {
    shuffle(&[Order::Seeded(1), Order::Seeded(2), Order::Seeded(3)]);
}

#[test]
fn t19_every_batch_in_every_order_of_its_lists_gives_the_same_fold() {
    // Each run the fold asks for, of each of the four sets, is run again
    // in every combination of its batch's lists' orders up to 8! of them
    // (past that, each list alone in every order up to 8 items and 2,000
    // seeded beyond, then 2,000 seeded combinations), every object's
    // members in a seeded order in each; one that decides otherwise fails
    // the run, and the fold refuses.
    shuffle(&[Order::Every]);
}

#[test]
fn t19_more_seeded_orders_give_the_same_fold() {
    shuffle(&[Order::Seeded(4), Order::Seeded(5), Order::Seeded(6)]);
}

#[test]
fn t19_a_refused_item_or_call_is_refused_alike_in_every_order() {
    // Each Q case's last item, or its call, under the every-order seam is
    // refused as in log order, detail and all: a builder's refusal names
    // what it found in the batch as built, and the other orders refuse
    // with its code; under the reversed and seeded orders, with its code
    // at its seq.
    let sh = shipped();
    for case in &cases("refused.json") {
        let name = name(case);
        let items = log(case);
        let refusal = |mut state: State| {
            if let Some(now) = case["input"].get("now") {
                for item in &items {
                    state.apply(item).unwrap();
                }
                let now = Period(now.as_str().unwrap().parse().unwrap());
                return state.due_events(now).unwrap_err();
            }
            let (last, before) = items.split_last().unwrap();
            for item in before {
                state.apply(item).unwrap();
            }
            state.apply(last).unwrap_err()
        };
        let want = refusal(State::new(sh));
        assert_eq!(want.error.code(), case["error"].as_str().unwrap(), "{name}");
        assert_eq!(refusal(State::arranged(sh, Order::Every)), want, "{name}");
        for order in [Order::Reversed, Order::Seeded(1), Order::Seeded(2)] {
            let got = refusal(State::arranged(sh, order));
            assert_eq!(
                (got.error, got.seq),
                (want.error, want.seq),
                "{name} {order:?}"
            );
        }
    }
}
