//! The prefix-scan implementation is kept here as a reference for the
//! indexed lookup and for the original order of refusals.

#[path = "../../tests/common/mod.rs"]
mod common;

use pneuma_profile::MemFactLog;

use super::*;

#[derive(Default)]
struct ScanWork {
    prefix_items: usize,
    lookups: usize,
    due_events: usize,
}

fn scan_written(
    log: &dyn FactLog,
    at: Seq,
    judge: &Judge,
) -> Result<(Vec<WrittenFinding>, ScanWork), Refusal> {
    let items = log.upto(at);
    let runs: Vec<Option<Option<RunStamp>>> = items.iter().map(|i| run_event(&i.record)).collect();
    let reads: BTreeSet<u64> = runs.iter().flatten().flatten().map(|s| s.read.0).collect();
    // The ids of the items after the one being folded.
    let mut later: BTreeSet<&RecordId> = items.iter().map(|i| &i.id).collect();
    let mut fold = State::new(judge.shipped);
    let mut due: BTreeMap<u64, Vec<Record>> = BTreeMap::new();
    // Each item folded as another record, by its logged id: a later
    // `prev` that names it names the record folded instead.
    let mut renamed: BTreeMap<RecordId, RecordId> = BTreeMap::new();
    let mut out = Vec::new();
    let mut work = ScanWork::default();
    for (i, item) in items.iter().enumerate() {
        let seq = item.seq.0;
        later.remove(&item.id);
        // Folded as itself now, an item's id names it again.
        renamed.remove(&item.id);
        let logged = chained(&item.record, &renamed);
        let mut folded = logged.clone();
        if let Some(stamp) = &runs[i] {
            let replayed = read_seq(stamp.as_ref(), seq).map(|read| {
                work.prefix_items += i;
                work.lookups += 1;
                let earlier = items[..i]
                    .iter()
                    .zip(&runs)
                    .map(|(e, r)| (e, r.as_ref().and_then(Option::as_ref).map(|s| s.read.0)));
                let k = place(earlier, &item.record, read);
                counterpart(
                    due.get(&read).map(Vec::as_slice).unwrap_or_default(),
                    &item.record,
                    k,
                )
            });
            if let Ok(Some(r)) = replayed {
                folded = r.clone();
            }
            out.extend(judge.finding(seq, &logged, stamp.as_ref(), replayed));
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
        fold.apply(&LogItem {
            seq: item.seq,
            received_at: item.received_at,
            id,
            record: folded,
        })?;
        if reads.contains(&seq) {
            if let Some(now) = fold.head_period() {
                let events = fold.due_events(now)?;
                work.due_events += events.len();
                due.insert(seq, events);
            }
        }
    }
    Ok((out, work))
}

fn compare_at(facts: &dyn FactLog, at: Seq, label: &str) {
    let shipped = common::shipped();
    let judge = Judge {
        shipped,
        without: None,
    };
    let original = State::as_of(facts, at, shipped);
    let expected = original.and_then(|state| {
        let (findings, _) = scan_written(facts, at, &judge)?;
        Ok((state, findings))
    });
    let got = fold_and_verify_written(facts, at, shipped);
    assert_eq!(got, expected, "{label} at {}", at.0);
}

struct Items<'a>(&'a [LogItem]);

impl FactLog for Items<'_> {
    fn upto(&self, at: Seq) -> &[LogItem] {
        &self.0[..self.0.partition_point(|item| item.seq <= at)]
    }

    fn by_id(&self, id: &RecordId) -> Option<&LogItem> {
        self.0.iter().find(|item| &item.id == id)
    }
}

#[test]
fn indexed_replay_matches_prefix_scans_at_every_cut() {
    for file in ["sessions.json", "refused.json"] {
        for case in common::cases(file) {
            let mut facts = MemFactLog::new();
            compare_at(&facts, Seq(0), common::name(&case));
            for item in common::log(&case) {
                let seq = item.seq;
                if facts.push(item).is_err() {
                    break;
                }
                compare_at(&facts, seq, common::name(&case));
            }
        }
    }
}

#[test]
fn wrong_read_stamps_keep_the_original_order_and_refusals() {
    let items = common::log(&common::session("H1-spine"));
    let i = items
        .iter()
        .position(|item| item.record.kind == Kind::Grade)
        .unwrap();
    let read = items[i].seq.0;
    for (label, value) in [
        ("zero read", Some(Data::decimal(0_u64))),
        ("same seq", Some(Data::decimal(read))),
        ("forward read", Some(Data::decimal(read + 2))),
        ("malformed", Some(Data::text("bad-seq"))),
        ("absent", None),
    ] {
        let mut changed = items.clone();
        let item = &mut changed[i];
        let Data::Map(fields) = &mut item.record.data else {
            panic!("stamp");
        };
        if let Some(value) = value {
            fields.insert("read".into(), value);
        } else {
            fields.remove("read");
        }
        if let Ok((id, _)) = seal(&item.record) {
            item.id = id;
        }
        // Keep the original later references. They can now refer to
        // a missing id, so the original fold must refuse first.
        let facts = Items(&changed);
        for item in &changed {
            compare_at(&facts, item.seq, label);
        }
    }
    // Preserve the seqs but remove a fact that a grade stamp names.
    let missing = RunStamp::from_data(&items[i].record.data).unwrap().read;
    let changed: Vec<_> = items
        .iter()
        .filter(|item| item.seq != missing)
        .cloned()
        .collect();
    let facts = Items(&changed);
    for item in &changed {
        compare_at(&facts, item.seq, "missing read seq");
    }

    let mut duplicate = items[i].clone();
    let last = items.last().unwrap();
    duplicate.seq = Seq(last.seq.0 + 1);
    duplicate.received_at = last.received_at;
    let mut changed = items;
    changed.push(duplicate);
    let at = changed.last().unwrap().seq;
    assert!(State::as_of(&Items(&changed), at, common::shipped()).is_err());
    compare_at(&Items(&changed), at, "duplicate event");
}

#[test]
fn written_replay_counts_index_work_instead_of_inspecting_prefixes() {
    let items = common::log(&common::session("H2-design-example"));
    let judge = Judge {
        shipped: common::shipped(),
        without: None,
    };
    for len in [items.len() / 2, items.len()] {
        let facts = common::fact_log(&items[..len]);
        let at = items[len - 1].seq;
        let (expected, scan) = scan_written(&facts, at, &judge).unwrap();
        let mut index = EarlierEvents::default();
        let actual = written_indexed(&facts, at, &judge, &mut index).unwrap();
        assert!(actual.as_logged);
        assert!(expected.is_empty());
        assert_eq!(actual.findings, expected);
        assert!(scan.lookups > 0);
        assert_eq!(index.work, scan.lookups + scan.due_events);
        assert!(index.work <= 2 * len, "index inspected {}", index.work);
        assert!(
            scan.prefix_items > 2 * len,
            "reference inspected {}",
            scan.prefix_items
        );
    }
}

#[test]
fn an_invalid_forward_read_still_consumes_one_due_position() {
    let items = common::log(&common::session("H1-spine"));
    let mut grade = items
        .iter()
        .find(|item| item.record.kind == Kind::Grade)
        .unwrap()
        .record
        .clone();
    let read = 20;
    let mut index = EarlierEvents::default();
    assert_eq!(index.next(read, &grade), None);
    let first = grade.clone();
    grade.at.push('1');
    let second = grade.clone();
    index.remember(read, vec![first, second.clone()]);
    assert_eq!(index.next(read, &grade), Some(&second));
    assert_eq!(index.next(read, &grade), None);
}
