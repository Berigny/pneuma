//! Distinct batch times (contract section 8.3; question 28's default):
//! under a clock that repeats a reading, steps back, or moves less than a
//! millisecond, its next reading in the same millisecond as the last
//! batch's, every batch opens at a `received_at` past the last one's,
//! waiting for the clock or refusing with `clock-behind`. On `MemLog` and
//! `SqliteLog`.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::time::Instant;

use common::writes::*;
use evidence_store::{MemLog, ScriptClock, SqliteLog};
use pneuma_vault::{Ledger, VaultError, CLOCK_PAUSE, CLOCK_READS};

/// Each batch's `received_at`, in log order: runs of one time.
fn batch_times(lines: &[(u64, String)]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (_, at) in lines {
        if out.last() != Some(at) {
            out.push(at.clone());
        }
    }
    out
}

fn distinct_on<L: Ledger>() {
    let clock = ScriptClock::from_timestamps([
        // Init: the genesis, then the rule sets' batch, whose clock
        // repeats, then moves half a millisecond, then one.
        t(0, 0),
        t(0, 0),
        t(0, 500_000),
        t(0, 1_000_000),
        // A capture, past it.
        t(5, 0),
        // A capture whose clock repeats the last reading, then moves.
        t(5, 0),
        t(5, 2_000_000),
        // A capture whose clock steps back, twice, then moves.
        t(4, 0),
        t(1, 999_000_000),
        t(5, 3_000_000),
        // Events whose clock moves less than a millisecond, its next
        // reading in the same millisecond as the last batch's, then past.
        t(5, 3_000_001),
        t(5, 3_999_999),
        t(5, 4_000_000),
        // Events whose clock reads in the last batch's millisecond with
        // more digits, then past it with more digits.
        t(5, 4_000_001),
        t(6, 123_456_789),
    ]);
    let rig = Rig::new();
    let mut v = rig.init::<L>(clock.clone());
    assert_eq!(text(v.last_received()), text(t(0, 1_000_000)));
    let mut batches = vec![text(t(0, 1_000_000))];
    for n in 1..=3 {
        let batch = capture(&mut v, n);
        let receipts = v.write_capture(&batch).unwrap().into_receipts();
        assert!(receipts
            .iter()
            .all(|r| r.received_at == receipts[0].received_at));
        batches.push(receipts[0].received_at.clone());
    }
    for scope in 1..=2 {
        let receipts = v.append_events(&[setting(scope, "on", &[])]).unwrap();
        batches.push(receipts[0].received_at.clone());
    }
    // Every reading was read, and each batch waited for exactly the ones
    // it had to.
    assert_eq!(clock.remaining(), 0);
    assert_eq!(
        batches,
        [
            t(0, 1_000_000),
            t(5, 0),
            t(5, 2_000_000),
            t(5, 3_000_000),
            t(5, 4_000_000),
            t(6, 123_000_000),
        ]
        .map(text)
    );
    // No two batches share a time, and each is past the last.
    let times = received(v.log());
    let runs = batch_times(&times);
    assert_eq!(runs.len(), 7, "{runs:?}");
    assert!(runs.windows(2).all(|w| w[0] < w[1]), "{runs:?}");
    assert_eq!(runs[1..], batches[..]);
}

#[test]
fn no_two_batches_share_a_received_at_under_a_clock_that_repeats_steps_back_or_moves_too_little() {
    distinct_on::<MemLog>();
    distinct_on::<SqliteLog>();
}

#[test]
fn a_batch_waits_at_most_100_readings_1_ms_apart() {
    assert_eq!(CLOCK_READS, 100);
    assert_eq!(CLOCK_PAUSE, std::time::Duration::from_millis(1));
}

fn refused_on<L: Ledger>() {
    let reads = usize::try_from(CLOCK_READS).unwrap();
    // Init, then a capture's batch at 5 s.
    let mut readings = vec![t(0, 0), t(0, 1_000_000), t(5, 0)];
    // The next batch: a clock stuck at the last batch's millisecond, or
    // behind it, for every reading it waits for.
    readings.extend((0..reads).map(|i| if i % 2 == 0 { t(5, 999_999) } else { t(1, 0) }));
    // The batch tried again, once the clock has moved.
    readings.push(t(5, 1_000_000));
    let clock = ScriptClock::from_timestamps(readings);
    let rig = Rig::new();
    let mut v = rig.init::<L>(clock.clone());
    let batch = capture(&mut v, 1);
    v.write_capture(&batch).unwrap().into_receipts();
    let at = head(v.log());
    let last = v.last_received();
    let next = capture(&mut v, 2);
    let started = Instant::now();
    assert_eq!(v.write_capture(&next).err(), Some(VaultError::ClockBehind));
    // It waited a pause after each reading, and wrote nothing.
    assert!(started.elapsed() >= CLOCK_PAUSE * CLOCK_READS);
    assert_eq!(clock.remaining(), 1);
    assert_eq!(head(v.log()), at);
    assert_eq!(v.last_received(), last);
    assert_eq!(blob_files(&rig.dir()).len(), 2);
    // Tried again, it writes at the clock's next millisecond.
    let receipts = v.write_capture(&next).unwrap().into_receipts();
    assert_eq!(receipts[0].received_at, text(t(5, 1_000_000)));
    assert_eq!(clock.remaining(), 0);
}

#[test]
fn a_batch_whose_clock_never_passes_the_last_is_refused_and_writes_nothing() {
    refused_on::<MemLog>();
    refused_on::<SqliteLog>();
}

#[test]
fn a_reopened_vault_opens_past_the_last_batch_in_its_log() {
    let clock = ScriptClock::from_timestamps([
        t(0, 0),
        t(0, 1_000_000),
        t(9, 0),
        // After the reopen: a reading behind the log's last batch, one in
        // its millisecond, then one past.
        t(3, 0),
        t(9, 500_000),
        t(9, 1_000_000),
    ]);
    let rig = Rig::new();
    let mut v = rig.init::<SqliteLog>(clock.clone());
    let batch = capture(&mut v, 1);
    v.write_capture(&batch).unwrap().into_receipts();
    drop(v);
    let mut v = pneuma_vault::Vault::<SqliteLog>::open(
        &rig.dir(),
        rig.seams(b"again"),
        Box::new(clock.clone()),
        &shipped,
    )
    .unwrap();
    assert_eq!(text(v.last_received()), text(t(9, 0)));
    let receipts = v.append_events(&[setting(1, "on", &[])]).unwrap();
    assert_eq!(receipts[0].received_at, text(t(9, 1_000_000)));
    assert_eq!(clock.remaining(), 0);
}
