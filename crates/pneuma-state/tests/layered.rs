//! The layered fold's work (contract, reading 61; T27): each item derives
//! the records it names, those whose period has come and those that read
//! what it changed, so what one item does is bounded by what it touches
//! and does not grow with the log. The work is counted, never timed. A long
//! log is made of the scripted sessions laid end to end, one period apart,
//! each with its own ids, keys and content hashes.
//!
//! E44-T03 compares mixed histories with a fresh recount at each prefix,
//! including log reopens and decay boundaries.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::{fact_log, log, session, shipped};
use pneuma_grade::RecallState;
use pneuma_profile::{
    deterministic_at, period_of, seal, Actor, Content, Data, Kind, LogItem, Period, Record,
    RecordId, RunStamp, Seq, Timestamp, PERIOD_SECS,
};
use pneuma_state::{Counted, Order, State};

/// The sessions laid end to end, each in a single period and between them
/// every kind a person or plain code writes.
const TILES: [&str; 10] = [
    "H14-note-cap",
    "H15-supersession",
    "H19-contradiction",
    "H25-link-moved",
    "H27-joint-use",
    "H36-erased-then-cited",
    "H49-note-linked-in-its-batch",
    "H55-cleared-turn",
    "H56-fork-counts-once",
    "H12-quote-and-id",
];

/// A key or hash of the tile `k`: its last eight hex digits mixed with `k`,
/// so no two tiles share a session, turn, scope or content hash.
fn mixed(s: &str, k: u64) -> String {
    let (head, tail) = s.split_at(s.len() - 8);
    let n = u64::from_str_radix(tail, 16).unwrap();
    let k = k.wrapping_mul(0x9e37_79b1) & 0xffff_ffff;
    format!("{head}{:08x}", n ^ k)
}

/// Whether a string is a key or a hash: 32 hex digits, or `sha256:` and
/// 64.
fn hashed(s: &str) -> bool {
    let hex = |t: &str| {
        t.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    };
    (s.len() == 32 && hex(s))
        || s.strip_prefix("sha256:")
            .is_some_and(|t| t.len() == 64 && hex(t))
}

/// The tile's text: an earlier item's id as that item's own in the tile,
/// any other key or hash mixed with `k`; a pair's ids each so, the lower
/// first.
fn remap(s: &str, ids: &BTreeMap<String, String>, k: u64) -> String {
    if let Some((a, b)) = s.split_once(',') {
        let (a, b) = (remap(a, ids, k), remap(b, ids, k));
        return if a < b {
            format!("{a},{b}")
        } else {
            format!("{b},{a}")
        };
    }
    match ids.get(s) {
        Some(id) => id.clone(),
        None if hashed(s) => mixed(s, k),
        None => s.to_string(),
    }
}

/// The tile's data; a set stays in ascending order.
fn remap_data(d: &Data, ids: &BTreeMap<String, String>, k: u64) -> Data {
    match d {
        Data::Text(s) => Data::Text(remap(s, ids, k)),
        Data::List(items) => {
            let sorted = items.windows(2).all(|w| w[0] < w[1]);
            let mut out: Vec<Data> = items.iter().map(|x| remap_data(x, ids, k)).collect();
            if sorted {
                out.sort();
            }
            Data::List(out)
        }
        Data::Map(m) => Data::Map(
            m.iter()
                .map(|(key, v)| (key.clone(), remap_data(v, ids, k)))
                .collect(),
        ),
    }
}

/// `t` moved by `secs`.
fn later(t: Timestamp, secs: i64) -> Timestamp {
    Timestamp {
        secs: t.secs + secs,
        nanos: t.nanos,
    }
}

/// Give a fixture item its own keys, prevs, seq and time in the mixed log.
/// A run keeps its rule and model versions and reads at the moved seq.
fn remap_record(
    r: &Record,
    ids: &BTreeMap<String, String>,
    tile: u64,
    shift: impl Fn(Timestamp) -> Timestamp,
    read_seq: impl FnOnce(Seq) -> Seq,
    periods: i64,
) -> Record {
    let mut r = r.clone();
    let at = pneuma_evidence::time::parse(&r.at).unwrap();
    r.at = deterministic_at(shift(at), &[]);
    r.subject.key = remap(&r.subject.key, ids, tile);
    if let Actor::Agent { id, .. } = &mut r.actor {
        let session = id.strip_prefix("agent:").unwrap();
        *id = format!("agent:{}", remap(session, ids, tile));
    }
    r.prev = r
        .prev
        .iter()
        .map(|p| RecordId::parse(&ids[p.as_str()]).unwrap())
        .collect();
    r.content = match &r.content {
        Content::Blob { hash } => Content::Blob {
            hash: remap(hash, ids, tile),
        },
        Content::Inline(d) => Content::Inline(remap_data(d, ids, tile)),
        other => other.clone(),
    };
    r.data = match RunStamp::from_data(&r.data) {
        Some(mut stamp) => {
            stamp.read = read_seq(stamp.read);
            stamp.period = Period(stamp.period.0 + periods);
            stamp.to_data()
        }
        None => remap_data(&r.data, ids, tile),
    };
    r
}

/// The sessions laid end to end, `n` tiles in all: tile `k` moved `k`
/// periods on, its seqs after the last tile's, its stamps read at the
/// moved seq and period, every key and hash its own, and every id the
/// moved record's own.
fn long_log(n: u64) -> Vec<LogItem> {
    let sessions: Vec<Vec<LogItem>> = TILES.iter().map(|name| log(&session(name))).collect();
    let mut out: Vec<LogItem> = Vec::new();
    for k in 0..n {
        let tile = &sessions[usize::try_from(k).unwrap() % sessions.len()];
        let periods = i64::try_from(k).unwrap();
        let shift = |t| later(t, periods * PERIOD_SECS);
        let base = out.last().map_or(0, |i| i.seq.0);
        let mut ids: BTreeMap<String, String> = BTreeMap::new();
        for item in tile {
            let r = remap_record(&item.record, &ids, k, shift, |s| Seq(s.0 + base), periods);
            let (id, _) = seal(&r).unwrap();
            ids.insert(item.id.to_string(), id.to_string());
            out.push(LogItem {
                seq: Seq(item.seq.0 + base),
                received_at: shift(item.received_at),
                id,
                record: r,
            });
        }
    }
    out
}

const MIXED_CASES: [&str; 9] = [
    "H17-chain",
    "H19-contradiction",
    "H25-link-moved",
    "H30-expiry",
    "H37-later-witness",
    "H42-linked-then-erased",
    "H55-cleared-turn",
    "H58-resume-counts-with-parent",
    "H61-withdrawn-turn",
];
const START_AGES: [i64; MIXED_CASES.len()] = [0, 0, 1, 2, 6, 7, 13, 14, 21];

/// An idle event that advances the head without naming any graded record.
fn idle_at(template: &Record, seq: Seq, at: Timestamp) -> LogItem {
    let mut record = template.clone();
    record.at = deterministic_at(at, &[]);
    record.subject.key = mixed(&record.subject.key, seq.0);
    let (id, _) = seal(&record).unwrap();
    LogItem {
        seq,
        received_at: at,
        id,
        record,
    }
}

/// Keep H28's original writes and advance its clock around the boundaries.
/// Merge the other sessions by received time at a rotating selection of
/// start ages. The millisecond offset keeps each original batch together
/// and distinct from other batches at that second.
fn mixed_history(rotation: usize, split_grade_write: bool) -> (Vec<LogItem>, RecordId) {
    let mut fade = log(&session("H28-fade"));
    let idle = fade[19].record.clone();
    fade.truncate(19);
    if split_grade_write {
        // Split the final, two-grade write into two batches in the same
        // period. Both grades still read at the same earlier seq.
        assert_eq!(fade[17].received_at, fade[18].received_at);
        assert_eq!(fade[17].record.kind, Kind::Grade);
        assert_eq!(fade[18].record.kind, Kind::Grade);
        fade[18].received_at.nanos += 25_000_000;
    }
    let written = period(&fade[8]);
    for age in [1, 2, 7, 14, 21, 210] {
        let boundary = (written + age) * PERIOD_SECS;
        for at in [
            Timestamp {
                secs: boundary - 1,
                nanos: 999_000_000,
            },
            Timestamp {
                secs: boundary,
                nanos: 0,
            },
        ] {
            fade.push(idle_at(&idle, Seq(fade.last().unwrap().seq.0 + 1), at));
        }
    }
    let fade_source = fade[8].id.clone();
    let tiles: Vec<_> = std::iter::once(fade)
        .chain(MIXED_CASES.iter().map(|name| log(&session(name))))
        .collect();
    let mut ordered = Vec::new();
    for (tile, items) in tiles.iter().enumerate() {
        let periods = if tile == 0 {
            0
        } else {
            START_AGES[(tile - 1 + rotation) % START_AGES.len()]
        };
        let shift = move |t: Timestamp| {
            let nanos = t.nanos + u32::try_from(tile).unwrap() * 1_000_000;
            assert!(
                nanos < 1_000_000_000,
                "fixture offset must stay within its second"
            );
            Timestamp {
                secs: t.secs + periods * PERIOD_SECS,
                nanos,
            }
        };
        ordered.extend(
            items
                .iter()
                .map(|i| (shift(i.received_at), tile, periods, shift, i)),
        );
    }
    ordered.sort_by_key(|(time, _, _, _, item)| (time.secs, time.nanos, item.seq));

    let mut ids = vec![BTreeMap::new(); tiles.len()];
    let mut seqs = vec![BTreeMap::new(); tiles.len()];
    let mut out = Vec::with_capacity(ordered.len());
    for (received_at, tile, periods, shift, item) in ordered {
        let seq = Seq(u64::try_from(out.len()).unwrap() + 1);
        let record = remap_record(
            &item.record,
            &ids[tile],
            u64::try_from(tile).unwrap(),
            shift,
            |read| seqs[tile][&read],
            periods,
        );
        let (id, _) = seal(&record).unwrap();
        ids[tile].insert(item.id.to_string(), id.to_string());
        seqs[tile].insert(item.seq, seq);
        out.push(LogItem {
            seq,
            received_at,
            id,
            record,
        });
    }
    (out, RecordId::parse(&ids[0][fade_source.as_str()]).unwrap())
}

fn due_bytes(state: &State) -> Vec<Vec<u8>> {
    state
        .due_events(state.head_period().unwrap())
        .unwrap()
        .iter()
        .map(|event| seal(event).unwrap().1)
        .collect()
}

fn same_prefix(layered: &State, scratch: &State, expected_due: &[Vec<u8>], label: &str) {
    let seq = scratch.head();
    assert_eq!(
        layered.records().len(),
        scratch.records().len(),
        "{label} at {seq}"
    );
    for (actual, expected) in layered.records().iter().zip(scratch.records()) {
        assert_eq!(actual, expected, "{label} at seq {seq}");
    }
    assert_eq!(layered.made(), scratch.made(), "{label} at seq {seq}");
    assert!(
        layered == scratch,
        "{label} at seq {seq}: log, grade history or moves"
    );
    assert!(
        due_bytes(layered) == expected_due,
        "{label} at seq {seq}: ordered due event bytes differ"
    );
}

#[test]
fn e44_t03_mixed_history_matches_fresh_recount_at_every_prefix() {
    let sh = shipped();
    for (rotation, split_grade_write) in [(0, false), (2, false), (5, true), (7, true)] {
        let (items, fade) = mixed_history(rotation, split_grade_write);
        let log = fact_log(&items);
        let same_batch = |i: usize| items[i - 1].received_at == items[i].received_at;
        let cuts = [
            (items.len() / 3..items.len())
                .find(|&i| !same_batch(i))
                .unwrap(),
            (2 * items.len() / 3..items.len())
                .find(|&i| same_batch(i))
                .unwrap(),
        ];
        let mut layered = State::new(sh);
        let mut scratch = State::scratch(sh);
        let mut resumed = None;
        let label = format!("mixed rotation {rotation}");
        let resumed_label = format!("{label}, reopened");
        for (i, item) in items.iter().enumerate() {
            if cuts.contains(&i) {
                // Reopen from the fact log at the cut, including within a
                // single stored write batch, then continue with its suffix.
                let reopened = State::as_of(&log, scratch.head(), sh).unwrap();
                same_prefix(&reopened, &scratch, &due_bytes(&scratch), &resumed_label);
                resumed = Some(reopened);
            }
            for state in [&mut layered, &mut scratch] {
                state.apply(item).unwrap_or_else(|e| panic!("{label}: {e}"));
            }
            let expected_due = due_bytes(&scratch);
            same_prefix(&layered, &scratch, &expected_due, &label);
            if let Some(state) = &mut resumed {
                state.apply(item).unwrap();
                same_prefix(state, &scratch, &expected_due, &resumed_label);
            }
            // H28's clock probes use either the exact start or the last
            // millisecond of a period. Its Established turn is never named
            // again, so every seventh period must count even after fading.
            if item.record.kind == Kind::IdleRun
                && matches!(item.received_at.nanos, 0 | 999_000_000)
            {
                let turn = layered.record(&fade).unwrap();
                let age = period(item) - turn.written.0;
                assert_eq!(
                    turn.ticks,
                    u64::try_from(age / 7).unwrap(),
                    "{label} at age {age}"
                );
                let expected_state = if age < 21 {
                    RecallState::In
                } else {
                    RecallState::Faded
                };
                assert_eq!(turn.state, expected_state, "{label} at age {age}");
            }
        }
    }
}

#[test]
fn e44_t03_a_thin_record_wakes_at_the_rolloff_boundary() {
    let sh = shipped();
    let items = log(&session("H29-roll-off"));
    let turn = &items[2];
    let boundary = (period(turn) + 1) * PERIOD_SECS;
    let just_before = idle_at(
        &items[6].record,
        Seq(7),
        Timestamp {
            secs: boundary - 1,
            nanos: 999_000_000,
        },
    );
    let at_boundary = idle_at(
        &items[6].record,
        Seq(8),
        Timestamp {
            secs: boundary,
            nanos: 0,
        },
    );
    let mut layered = State::new(sh);
    let mut scratch = State::scratch(sh);
    for item in items[..6].iter().chain([&just_before, &at_boundary]) {
        layered.apply(item).unwrap();
        scratch.apply(item).unwrap();
        let expected_due = due_bytes(&scratch);
        same_prefix(&layered, &scratch, &expected_due, "thin roll-off");
        if item.seq == just_before.seq {
            assert_eq!(layered.record(&turn.id).unwrap().state, RecallState::In);
            assert!(expected_due.is_empty());
        }
    }
    assert_eq!(
        layered.record(&turn.id).unwrap().state,
        RecallState::RolledOff
    );
}

/// Each item's work as the fold takes it, folded one item at a time. At
/// each item that opens a period, the count of records whose view it
/// changed besides those it names: the views that changed by themselves.
fn work(mut state: State, items: &[LogItem]) -> (State, Vec<[usize; 7]>, Vec<usize>) {
    let mut out = Vec::with_capacity(items.len());
    let mut changed = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let opens = i > 0 && period(item) != period(&items[i - 1]);
        let before = opens.then(|| state.records().to_vec());
        state.apply(item).unwrap();
        out.push(state.work());
        if let Some(before) = before {
            let after = state.records();
            changed.push(before.iter().zip(after).filter(|(b, a)| b != a).count());
        }
    }
    (state, out, changed)
}

/// The most of each count over a run of items.
fn most(counts: &[[usize; 7]]) -> [usize; 7] {
    let mut out = [0; 7];
    for c in counts {
        for (o, x) in out.iter_mut().zip(c) {
            *o = (*o).max(*x);
        }
    }
    out
}

/// A period's item.
fn period(i: &LogItem) -> i64 {
    period_of(i.received_at).0
}

/// T27: over sixty periods of sessions, the most work any one item does
/// in the last thirty is no more than in the thirty before, counting
/// apart the views of records whose period came: what an item derives,
/// and the records whose due events it asks again, do not grow with the
/// log. Those views are each one that changed by
/// itself, an Established record's fade tick or a Thin record's roll-off,
/// which its view and due events show (design 5), and no more. A scratch
/// fold derives every record at every item, and so more the longer the
/// log. The layered fold equals the scratch fold at the end of the first
/// twenty-five tiles, which spans a record's three fade ticks, and gives
/// the same due events.
#[test]
fn t27_an_item_s_work_does_not_grow_with_the_log() {
    let sh = shipped();
    let items = long_log(60);
    let (fold, counts, changed) = work(State::new(sh), &items);
    let records = fold.records().len();
    // Where each tile starts: each in a period of its own.
    let starts: Vec<usize> = (0..items.len())
        .filter(|&i| i == 0 || period(&items[i]) != period(&items[i - 1]))
        .collect();
    assert_eq!(starts.len(), 60);
    // The views of records the item touched, apart from those whose
    // period came, and the records whose due events it asked besides
    // those whose view it built.
    let touched: Vec<[usize; 7]> = counts
        .iter()
        .map(|c| {
            [
                c[0],
                c[1] - c[5],
                c[2],
                c[3],
                c[4],
                0,
                c[6].saturating_sub(c[1]),
            ]
        })
        .collect();
    let early = most(&touched[starts[0]..starts[30]]);
    let late = most(&touched[starts[30]..]);
    let names = [
        "derived", "views", "evidence", "places", "standing", "timed", "asked",
    ];
    for (set, (e, l)) in names.iter().zip(early.iter().zip(&late)) {
        assert!(l <= e, "{set}: {l} late against {e} early");
    }
    // Every count is reached: the sessions log supersessions, place claims
    // and records whose due events are asked again.
    assert!(
        early
            .iter()
            .zip(&names)
            .all(|(e, set)| *e > 0 || *set == "timed"),
        "{early:?}"
    );
    // Each item derives a handful of records, never the log's, and asks
    // for at most one evidence batch and one standing run.
    assert!(
        late[0] * 10 < records && late[1] * 10 < records,
        "{late:?} of {records}"
    );
    assert!(late[2] <= 1 && late[4] <= 1, "{late:?}");
    // The views of records whose period came are those that changed by
    // themselves: only the item opening a period builds any, and each
    // changed.
    for (i, c) in counts.iter().enumerate() {
        assert!(c[5] == 0 || starts.contains(&i), "item {i}: {c:?}");
    }
    for (n, &i) in starts[1..].iter().enumerate() {
        assert!(
            counts[i][5] <= changed[n],
            "item {i}: {:?} {}",
            counts[i],
            changed[n]
        );
    }

    // A scratch fold derives every record at every item: more at the end
    // of the twentieth tile than of the tenth, and many times what any
    // item of the layered fold derives.
    let cut = starts[25];
    let (scratch, scratch_counts, _) = work(State::scratch(sh), &items[..cut]);
    let at = |i: usize| scratch_counts[i - 1][0];
    // It builds every record's view as it derives each.
    assert!(scratch_counts.iter().all(|c| c[1] == c[0]));
    assert!(
        at(starts[20]) > at(starts[10]) * 3 / 2,
        "{} {}",
        at(starts[10]),
        at(starts[20])
    );
    assert!(at(starts[20]) > late[0] * 10);
    let (layered, _, _) = work(State::new(sh), &items[..cut]);
    assert!(layered == scratch);
    let now = layered.head_period().unwrap();
    let due = layered.due_events(now).unwrap();
    assert_eq!(due, scratch.due_events(now).unwrap());
    // `due_events` asks only the records with a grade event due, where the
    // scratch fold asks every record.
    let subjects: BTreeSet<&str> = due
        .iter()
        .filter(|e| e.kind == Kind::Grade)
        .map(|e| e.subject.key.as_str())
        .collect();
    assert!(layered.due_asked() > 0);
    assert!(layered.due_asked() <= subjects.len());
    assert_eq!(scratch.due_asked(), scratch.records().len());
}

/// T27, with T17's refused item: a model's claim that names no place,
/// which the place set's builder refuses, as the item that opens H29's
/// second period, where the Thin turn rolls off. The layered fold took
/// the turn off its schedule as the period opened; refused, the item
/// leaves the fold as it was, so the next item, which opens the period
/// again, rolls the turn off as the scratch fold does.
#[test]
fn t27_a_refused_item_that_opens_a_period_leaves_the_schedule_as_it_was() {
    let sh = shipped();
    let items = log(&session("H29-roll-off"));
    let at = 6;
    assert!(period(&items[at]) > period(&items[at - 1]));
    assert_eq!(items[4].record.kind, Kind::PlaceClaim);
    let turn = items[2].id.to_string();
    let claim = common::record(&serde_json::json!({
        "kind": "place-claim",
        "subject": {"type": "record", "key": turn},
        "actor": {
            "kind": "agent",
            "id": format!("agent:{}", "5e".repeat(16)),
            "on_behalf_of": format!("human:{}", "7a".repeat(16)),
        },
        "at": items[at].record.at,
        "prev": [],
        "content": {"inline": {"address": [], "also": []}},
        "data": {},
    }));
    let (id, _) = seal(&claim).unwrap();
    let refused = LogItem {
        seq: items[at].seq,
        received_at: items[at].received_at,
        id,
        record: claim,
    };
    // Under each seam as well: the fold taken back keeps its seam, and
    // the runs it asked for, the refused item's own batch among them; it
    // goes on as a fold of the same seam that never saw the item, and the
    // fold with no seam as the scratch fold.
    let seams: [fn() -> State; 3] = [
        || State::new(shipped()),
        || State::without(shipped(), Counted::Setting),
        || State::arranged(shipped(), Order::Reversed),
    ];
    for (k, seam) in seams.iter().enumerate() {
        let mut fold = seam();
        let mut fresh = seam();
        let mut scratch = State::scratch(sh);
        for item in &items[..at] {
            fold.apply(item).unwrap();
            fresh.apply(item).unwrap();
            scratch.apply(item).unwrap();
        }
        let before = fold.clone();
        assert!(fold.apply(&refused).is_err());
        assert!(scratch.apply(&refused).is_err());
        assert!(fold == before);
        assert!(
            fold.runs_kept() > before.runs_kept(),
            "{:?}",
            fold.runs_kept()
        );
        for item in &items[at..] {
            fold.apply(item).unwrap();
            fresh.apply(item).unwrap();
            scratch.apply(item).unwrap();
            assert!(fold == fresh, "seq {}", item.seq.0);
            if k == 0 {
                assert!(fold == scratch, "seq {}", item.seq.0);
                let now = fold.head_period().unwrap();
                assert_eq!(
                    fold.due_events(now).unwrap(),
                    scratch.due_events(now).unwrap()
                );
            }
        }
    }
}

/// T27, with what the layered fold leaves alone: a project setting reads
/// forward only, so capture switched off after H1's turns changes none of
/// them, in the layered fold, which derives no record for it, and in the
/// scratch fold, which derives every one (reading 61).
#[test]
fn t27_a_later_project_setting_changes_no_earlier_record() {
    let sh = shipped();
    let items = log(&session("H1-spine"));
    let first = &items[0];
    assert_eq!(first.record.kind, Kind::Setting);
    let mut off = first.record.clone();
    off.prev = vec![first.id.clone()];
    if let Content::Inline(Data::Map(m)) = &mut off.content {
        m.insert("capture".to_string(), Data::text("off"));
    }
    let item = after(items.last().unwrap(), off);
    for (fresh, every) in [(State::new(sh), false), (State::scratch(sh), true)] {
        let mut fold = fresh;
        for i in &items {
            fold.apply(i).unwrap();
        }
        let before = fold.records().to_vec();
        fold.apply(&item).unwrap();
        assert_eq!(fold.records(), before.as_slice());
        let n = if every { before.len() } else { 0 };
        assert_eq!(fold.work()[..2], [n, n]);
    }
}

/// T27, for the standing set: over every scripted session with a
/// supersession or a contradiction, and over the long log, the layered
/// fold runs the standing set again at an item exactly when the standing
/// batch, built again from the records' counts and caps, differs from the
/// one before it (reading 61).
#[test]
fn t27_the_standing_run_runs_again_exactly_when_its_input_changes() {
    let sh = shipped();
    let mut logs: Vec<(String, Vec<LogItem>)> = common::cases("sessions.json")
        .iter()
        .map(|c| (common::name(c).to_string(), log(c)))
        .collect();
    logs.push(("long".to_string(), long_log(6)));
    let mut runs = 0;
    for (name, items) in &logs {
        let mut fold = State::new(sh);
        let mut was: Option<String> = None;
        for (i, item) in items.iter().enumerate() {
            if fold.apply(item).is_err() {
                continue;
            }
            let now = fold.standing_input();
            let ran = fold.work()[4] == 1;
            assert_eq!(ran, now != was && now.is_some(), "{name} at item {i}");
            runs += usize::from(ran);
            if now.is_some() {
                was = now;
            }
        }
    }
    assert!(runs > 10, "{runs}");
}

/// The item `record` would be after `last`, one second later, sealed.
fn after(last: &LogItem, mut record: pneuma_profile::Record) -> LogItem {
    let at = Timestamp {
        secs: last.received_at.secs + 1,
        nanos: 0,
    };
    record.at = pneuma_evidence::time::format_secs(at.secs).replace('Z', ".000Z");
    let (id, _) = seal(&record).unwrap();
    LogItem {
        seq: Seq(last.seq.0 + 1),
        received_at: at,
        id,
        record,
    }
}

/// T27, for a turn key: H7's turns of one key already name two prompts,
/// so a fourth naming the first prompt again changes no other turn's
/// count, and the layered fold derives it alone (reading 61); the
/// scratch fold gives the same records.
#[test]
fn t27_a_turn_of_a_key_that_already_clashes_derives_itself_alone() {
    let sh = shipped();
    let items = log(&session("H7-sibling-stops"));
    let turns: Vec<&LogItem> = items
        .iter()
        .filter(|i| i.record.kind == Kind::Turn)
        .collect();
    assert_eq!(turns.len(), 3);
    let mut again = turns[0].record.clone();
    again.subject.key = mixed(&again.subject.key, 1);
    let item = after(items.last().unwrap(), again);
    let mut folds = [State::new(sh), State::scratch(sh)];
    for fold in &mut folds {
        for i in &items {
            fold.apply(i).unwrap();
        }
        fold.apply(&item).unwrap();
    }
    assert_eq!(folds[0].records(), folds[1].records());
    assert_eq!(folds[0].work()[0], 1, "{:?}", folds[0].work());
}

/// The items at `seqs` written again at `secs` after the log's last
/// item, after it in seq: each id they give their own items the copy's
/// own, each other key or hash mixed with `k`, and the ids, session and
/// scope in `kept` as they were.
fn again(
    items: &[LogItem],
    seqs: std::ops::RangeInclusive<u64>,
    k: u64,
    secs: i64,
    kept: &BTreeSet<String>,
) -> Vec<LogItem> {
    let last = items.last().unwrap();
    let mut ids: BTreeMap<String, String> = kept.iter().map(|s| (s.clone(), s.clone())).collect();
    let mut out = Vec::new();
    for (n, item) in items.iter().filter(|i| seqs.contains(&i.seq.0)).enumerate() {
        let mut r = item.record.clone();
        let at = Timestamp {
            secs: last.received_at.secs + secs,
            nanos: 0,
        };
        r.at = pneuma_evidence::time::format_secs(at.secs).replace('Z', ".000Z");
        r.subject.key = remap(&r.subject.key, &ids, k);
        r.prev = r
            .prev
            .iter()
            .map(|p| RecordId::parse(&ids[p.as_str()]).unwrap())
            .collect();
        r.content = match &r.content {
            Content::Blob { hash } => Content::Blob {
                hash: remap(hash, &ids, k),
            },
            Content::Inline(d) => Content::Inline(remap_data(d, &ids, k)),
            other => other.clone(),
        };
        r.data = remap_data(&r.data, &ids, k);
        let (id, _) = seal(&r).unwrap();
        ids.insert(item.id.to_string(), id.to_string());
        out.push(LogItem {
            seq: Seq(last.seq.0 + u64::try_from(n).unwrap() + 1),
            received_at: at,
            id,
            record: r,
        });
    }
    out
}

/// T27, for later citations: H2's second session quotes and checks a
/// record of the first in one batch. Written twice more in that session
/// in one batch, and once more after it, it cites the record again each
/// time, which is counted once for the session: each fold takes every
/// batch, gives the record the items it had, and the two folds agree
/// (reading 61).
#[test]
fn t27_a_session_citing_a_record_again_counts_it_once() {
    let sh = shipped();
    let mut items = log(&session("H2-design-example"));
    let kinds: Vec<Kind> = items[19..25].iter().map(|i| i.record.kind).collect();
    assert_eq!(
        kinds,
        [
            Kind::Prompt,
            Kind::Turn,
            Kind::Witness,
            Kind::Check,
            Kind::Check,
            Kind::PlaceClaim
        ]
    );
    let cited = items[8].id.clone();
    let mut kept: BTreeSet<String> = items[..19].iter().map(|i| i.id.to_string()).collect();
    for field in ["session", "scope"] {
        if let Some(Data::Text(s)) = items[20].record.data.get(field) {
            kept.insert(s.clone());
        }
    }
    let mut fold = State::new(sh);
    for item in &items {
        fold.apply(item).unwrap();
    }
    let items_of = |f: &State| common::view_json(f.record(&cited).unwrap())["items"].clone();
    let had = items_of(&fold);
    assert!(had.to_string().contains("later-citation"), "{had}");
    for (k, secs) in [(1, 10), (2, 0), (3, 10)] {
        let copy = again(&items, 20..=25, k, secs, &kept);
        items.extend(copy);
    }
    let mut folds = [State::new(sh), State::scratch(sh)];
    for f in &mut folds {
        for item in &items {
            f.apply(item).unwrap();
        }
    }
    assert!(folds[0] == folds[1]);
    assert_eq!(items_of(&folds[0]), had);
}
