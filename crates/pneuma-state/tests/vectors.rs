//! Every case of `spikes/vectors/state/` through the crate: each scripted
//! session's and each random log's steps, seq by seq, and its final views
//! (contract, sections 2 to 8: T1-T4, T6, T8, T10 at every seq, and T2 and
//! T11 at each log's last), and each refused item or call (T3).

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use common::{cases, fact_log, final_json, first_difference, log, name, Folding, Step};
use pneuma_profile::{period_of, seal, Period, RecordId, Seq};
use pneuma_state::State;
use serde_json::Value;

/// Folds a case's log item by item and checks each step and the final
/// views against the case's, then the fold of the whole log at once.
fn check(case: &Value) {
    let name = name(case);
    let items = log(case);
    let steps = case["expect"]["steps"].as_array().unwrap();
    assert_eq!(steps.len(), items.len(), "{name}: one step per seq");
    let mut f = Folding::new(State::new(common::shipped()));
    for (item, want) in items.iter().zip(steps) {
        // T1: each item's id is its record's seal.
        let (id, _) = seal(&item.record).unwrap();
        assert_eq!(id, item.id, "{name} seq {}", item.seq.0);
        let got: Step = f.step(item);
        let got = got.json();
        assert!(
            &got == want,
            "{name} seq {}: {}",
            item.seq.0,
            first_difference(want, &got, "step")
        );
    }
    let want = &case["expect"]["final"];
    let got = f.last();
    assert!(
        &got == want,
        "{name} final: {}",
        first_difference(want, &got, "final")
    );
    // Each view by its id, and no view of an item that is not graded.
    for v in f.state.records() {
        let id = RecordId::parse(&v.record).unwrap();
        assert_eq!(f.state.record(&id), Some(v), "{name}");
    }
    for item in &items {
        if f.state
            .records()
            .iter()
            .all(|v| v.record != item.id.as_str())
        {
            assert_eq!(f.state.record(&item.id), None, "{name}");
        }
    }
    // T11: at the end, the events written leave none due.
    let now = f.state.head_period().unwrap();
    assert!(
        f.state.due_events(now).unwrap().is_empty(),
        "{name}: due at the end"
    );
    // T2: the fold of the log as of its last seq.
    let last = items.last().unwrap().seq;
    let whole = State::as_of(&fact_log(&items), last, common::shipped()).unwrap();
    assert!(
        final_json(&whole) == *want,
        "{name} as_of: {}",
        first_difference(want, &final_json(&whole), "final")
    );
}

#[test]
fn every_scripted_session_folds_to_its_steps() {
    let all = cases("sessions.json");
    assert_eq!(all.len(), 53);
    for case in &all {
        check(case);
    }
}

#[test]
fn every_random_log_folds_to_its_steps() {
    let all = cases("random.json");
    assert_eq!(all.len(), 10);
    for case in &all {
        check(case);
    }
}

#[test]
fn each_refused_item_or_call_is_refused_and_changes_nothing() {
    let all = cases("refused.json");
    assert_eq!(all.len(), 16);
    for case in &all {
        let name = name(case);
        let want = case["error"].as_str().unwrap();
        let items = log(case);
        let mut state = State::new(common::shipped());
        if let Some(now) = case["input"].get("now") {
            for item in &items {
                state.apply(item).unwrap();
            }
            let now = Period(now.as_str().unwrap().parse().unwrap());
            let got = state.due_events(now).unwrap_err();
            assert_eq!(got.error.code(), want, "{name}");
            assert_eq!(got.seq, Some(state.head()), "{name}");
            continue;
        }
        let (last, before) = items.split_last().unwrap();
        for item in before {
            state.apply(item).unwrap();
        }
        let views = final_json(&state);
        let head = state.head();
        let got = state.apply(last).unwrap_err();
        assert_eq!(got.error.code(), want, "{name}: {got}");
        assert_eq!(got.seq, Some(last.seq), "{name}");
        assert_eq!(
            got.to_string(),
            format!("{want} at seq {}: {}", last.seq.0, got.detail)
        );
        assert_eq!(state.head(), head, "{name}");
        assert_eq!(final_json(&state), views, "{name}");
        // T3: the fold is the fold of the log without the item, the grades
        // and moves it keeps for later seqs included.
        let without = State::as_of(&fact_log(before), head, common::shipped()).unwrap();
        let now = without.head_period().unwrap();
        let due = |s: &State| -> Vec<String> {
            s.due_events(now)
                .unwrap()
                .iter()
                .map(|e| seal(e).unwrap().0.as_str().to_string())
                .collect()
        };
        assert_eq!(due(&state), due(&without), "{name}");
    }
}

#[test]
fn an_empty_fold_has_no_period() {
    let state = State::new(common::shipped());
    assert_eq!(state.head(), Seq(0));
    assert_eq!(state.head_period(), None);
    assert!(state.records().is_empty() && state.made().is_empty());
    let got = state.due_events(Period(0)).unwrap_err();
    assert_eq!(got.error.code(), "bad-period");
    assert_eq!(got.seq, None);
    assert_eq!(got.to_string(), "bad-period: an empty fold has no period");
    assert_eq!(
        format!("{state:?}"),
        "State { head: Seq(0), without: None, records: [], made: [], .. }"
    );
}

#[test]
fn due_events_read_only_at_the_heads_period() {
    let case = common::session("H1-spine");
    let items = log(&case);
    let state = State::as_of(&fact_log(&items), Seq(5), common::shipped()).unwrap();
    let now = period_of(items[4].received_at);
    assert_eq!(state.head_period(), Some(now));
    assert!(state.due_events(now).is_ok());
    for other in [Period(now.0 - 1), Period(now.0 + 1)] {
        let got = state.due_events(other).unwrap_err();
        assert_eq!(got.error.code(), "bad-period");
        assert_eq!(got.seq, Some(Seq(5)));
    }
}

#[test]
fn as_of_stops_at_its_seq() {
    let case = common::session("H1-spine");
    let items = log(&case);
    let fl = fact_log(&items);
    for at in [0, 1, 7, items.len()] {
        let seq = Seq(u64::try_from(at).unwrap());
        let state = State::as_of(&fl, seq, common::shipped()).unwrap();
        assert_eq!(state.head(), seq);
        let mut one = State::new(common::shipped());
        for item in &items[..at] {
            one.apply(item).unwrap();
        }
        assert_eq!(final_json(&state), final_json(&one));
    }
}

#[test]
fn no_written_event_reads_inside_its_own_write_batch() {
    // The writer cannot know a batch's `received_at` before CER commits
    // it, so each event it writes reads at a seq before its own write
    // batch: a relink's recount reads at the seq its link event reads at
    // (reading 40), not at the link event.
    let mut all = cases("sessions.json");
    all.extend(cases("random.json"));
    let mut stamped = 0;
    for case in &all {
        let name = name(case);
        let items = log(case);
        for item in &items {
            let Some(stamp) = pneuma_profile::RunStamp::from_data(&item.record.data) else {
                continue;
            };
            let first = items
                .iter()
                .find(|i| i.received_at == item.received_at)
                .unwrap()
                .seq;
            assert!(
                stamp.read < first,
                "{name} seq {}: reads at {} in its own write batch from seq {}",
                item.seq.0,
                stamp.read.0,
                first.0
            );
            stamped += 1;
        }
    }
    assert!(stamped > 400, "{stamped}");
}
