//! The layered fold's work (contract, reading 61; T27): each item derives
//! the records it names, those whose period has come and those that read
//! what it changed, so what one item does is bounded by what it touches
//! and does not grow with the log. The work is counted, never timed. A long
//! log is made of the scripted sessions laid end to end, one period apart,
//! each with its own ids, keys and content hashes.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::{log, session, shipped};
use pneuma_profile::{
    seal, Content, Data, Kind, LogItem, Period, RecordId, RunStamp, Seq, Timestamp, PERIOD_SECS,
};
use pneuma_state::State;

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

/// The sessions laid end to end, `n` tiles in all: tile `k` moved `k`
/// periods on, its seqs after the last tile's, its stamps read at the
/// moved seq and period, every key and hash its own, and every id the
/// moved record's own.
fn long_log(n: u64) -> Vec<LogItem> {
    let sessions: Vec<Vec<LogItem>> = TILES.iter().map(|name| log(&session(name))).collect();
    let mut out: Vec<LogItem> = Vec::new();
    for k in 0..n {
        let tile = &sessions[usize::try_from(k).unwrap() % sessions.len()];
        let shift = i64::try_from(k).unwrap() * PERIOD_SECS;
        let base = out.last().map_or(0, |i| i.seq.0);
        let mut ids: BTreeMap<String, String> = BTreeMap::new();
        for item in tile {
            let mut r = item.record.clone();
            let at = pneuma_evidence::time::parse(&r.at).unwrap();
            let at = pneuma_evidence::time::format_secs(at.secs + shift);
            r.at = at.replace('Z', ".000Z");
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
            r.data = match RunStamp::from_data(&r.data) {
                Some(mut stamp) => {
                    stamp.read = Seq(stamp.read.0 + base);
                    stamp.period = Period(stamp.period.0 + i64::try_from(k).unwrap());
                    stamp.to_data()
                }
                None => remap_data(&r.data, &ids, k),
            };
            let (id, _) = seal(&r).unwrap();
            ids.insert(item.id.to_string(), id.to_string());
            out.push(LogItem {
                seq: Seq(item.seq.0 + base),
                received_at: later(item.received_at, shift),
                id,
                record: r,
            });
        }
    }
    out
}

/// Each item's work as the fold takes it, folded one item at a time. At
/// each item that opens a period, the count of records whose view it
/// changed besides those it names: the views that changed by themselves.
fn work(mut state: State, items: &[LogItem]) -> (State, Vec<[usize; 6]>, Vec<usize>) {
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
fn most(counts: &[[usize; 6]]) -> [usize; 6] {
    let mut out = [0; 6];
    for c in counts {
        for (o, x) in out.iter_mut().zip(c) {
            *o = (*o).max(*x);
        }
    }
    out
}

/// A period's item.
fn period(i: &LogItem) -> i64 {
    pneuma_profile::period_of(i.received_at).0
}

/// T27: over sixty periods of sessions, the most work any one item does
/// in the last thirty is no more than in the thirty before, counting
/// apart the views of records whose period came: what an item derives
/// does not grow with the log. Those views are each one that changed by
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
    // period came.
    let touched: Vec<[usize; 6]> = counts
        .iter()
        .map(|c| [c[0], c[1] - c[5], c[2], c[3], c[4], 0])
        .collect();
    let early = most(&touched[starts[0]..starts[30]]);
    let late = most(&touched[starts[30]..]);
    for (set, (e, l)) in ["derived", "views", "evidence", "places", "standing"]
        .iter()
        .zip(early.iter().zip(&late))
    {
        assert!(l <= e, "{set}: {l} late against {e} early");
    }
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
    let mut fold = State::new(sh);
    let mut scratch = State::scratch(sh);
    for item in &items[..at] {
        fold.apply(item).unwrap();
        scratch.apply(item).unwrap();
    }
    let before = fold.clone();
    assert!(fold.apply(&refused).is_err());
    assert!(scratch.apply(&refused).is_err());
    assert!(fold == before);
    for item in &items[at..] {
        fold.apply(item).unwrap();
        scratch.apply(item).unwrap();
        assert!(fold == scratch, "seq {}", item.seq.0);
        let now = fold.head_period().unwrap();
        assert_eq!(
            fold.due_events(now).unwrap(),
            scratch.due_events(now).unwrap()
        );
    }
}
