//! F3.6's replay of written events (contract, section 12): `replay` and
//! `verify_written` over every vector log, which the writer wrote right,
//! and over copies with planted errors, each found exactly once with its
//! code, seq, subject, field and rules (T20-T23).

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeMap;

use common::{cases, fact_log, log, name, session, shipped};
use pneuma_profile::{
    seal, Content, Data, FactLog, Kind, LogItem, Record, RecordId, RunStamp, Seq, Timestamp,
};
use pneuma_state::{
    replay, verify_written, verify_written_without, Mismatch, State, StateError, WrittenFinding,
    NOTHING_DUE,
};

/// Every vector log: the scripted sessions, then the random logs.
fn every_log() -> Vec<(String, Vec<LogItem>)> {
    let mut all = cases("sessions.json");
    all.extend(cases("random.json"));
    all.iter().map(|c| (name(c).to_string(), log(c))).collect()
}

fn last(items: &[LogItem]) -> Seq {
    items.last().unwrap().seq
}

/// The findings of a log up to its last seq.
fn findings(items: &[LogItem]) -> Vec<WrittenFinding> {
    verify_written(&fact_log(items), last(items), shipped()).unwrap()
}

/// Sets the member at `path` of an object, which must hold it.
fn put(d: &mut Data, path: &[&str], v: Data) {
    let Data::Map(m) = d else {
        panic!("not an object at {path:?}")
    };
    match path {
        [only] => {
            assert!(m.insert((*only).to_string(), v).is_some(), "{only}");
        }
        [first, rest @ ..] => put(m.get_mut(*first).unwrap(), rest, v),
        [] => panic!("no path"),
    }
}

fn inline_mut(r: &mut Record) -> &mut Data {
    match &mut r.content {
        Content::Inline(d) => d,
        _ => panic!("no inline content"),
    }
}

/// The record's stamp, which must read back to its data.
fn stamp(r: &Record) -> RunStamp {
    let s = RunStamp::from_data(&r.data).unwrap();
    assert_eq!(s.to_data(), r.data);
    s
}

/// A copy of a log with the record at `seq` changed and sealed again. With
/// `rechain`, every later `prev` that named it names it as changed, sealed
/// again in turn, as a writer that chains to what it logged would write.
fn plant(
    items: &[LogItem],
    seq: u64,
    edit: impl FnOnce(&mut Record),
    rechain: bool,
) -> Vec<LogItem> {
    let mut out = items.to_vec();
    let i = usize::try_from(seq - 1).unwrap();
    assert_eq!(out[i].seq, Seq(seq));
    let before = out[i].record.clone();
    edit(&mut out[i].record);
    assert_ne!(out[i].record, before, "the plant changes the record");
    let mut renamed: BTreeMap<RecordId, RecordId> = BTreeMap::new();
    let id = seal(&out[i].record).unwrap().0;
    renamed.insert(out[i].id.clone(), id.clone());
    out[i].id = id;
    if rechain {
        let mut chained = 0;
        for item in &mut out[i + 1..] {
            if item.record.prev.iter().any(|p| renamed.contains_key(p)) {
                for p in &mut item.record.prev {
                    if let Some(to) = renamed.get(p) {
                        p.clone_from(to);
                    }
                }
                let id = seal(&item.record).unwrap().0;
                renamed.insert(item.id.clone(), id.clone());
                item.id = id;
                chained += 1;
            }
        }
        assert!(chained > 0, "a later prev names the planted record");
    }
    out
}

/// A copy of a log with one more item: `rec`, read at the log's last seq,
/// received a second after it.
fn append(items: &[LogItem], mut rec: Record) -> Vec<LogItem> {
    let end = items.last().unwrap();
    put(&mut rec.data, &["read"], Data::decimal(end.seq.0));
    let mut out = items.to_vec();
    out.push(LogItem {
        seq: Seq(end.seq.0 + 1),
        received_at: Timestamp {
            secs: end.received_at.secs + 1,
            nanos: end.received_at.nanos,
        },
        id: seal(&rec).unwrap().0,
        record: rec,
    });
    out
}

/// The finding a planted record at `seq` of `items` gives.
fn found(
    finding: Mismatch,
    items: &[LogItem],
    seq: u64,
    field: &str,
    rules: &[&str],
) -> WrittenFinding {
    let i = usize::try_from(seq - 1).unwrap();
    WrittenFinding {
        finding,
        seq: Seq(seq),
        subject: items[i].record.subject.key.clone(),
        field: field.to_string(),
        rules: rules.iter().map(|r| (*r).to_string()).collect(),
    }
}

fn session_log(wanted: &str) -> Vec<LogItem> {
    log(&session(wanted))
}

// The plants, one for each finding, on events the writer wrote: H1's
// promotion at seq 18 (prev seq 12) and its first write at seq 12; H28's
// fade tick at 22 and roll-off at 21; H15's demotion at 44; H25's
// confirmed link at 16.

fn grade_plant(rechain: bool) -> (Vec<LogItem>, WrittenFinding) {
    let h1 = session_log("H1-spine");
    let items = plant(
        &h1,
        12,
        |r| put(inline_mut(r), &["grade"], Data::text("established")),
        rechain,
    );
    let want = found(Mismatch::Grade, &items, 12, "inline.grade", &[]);
    (items, want)
}

fn decay_plant() -> (Vec<LogItem>, WrittenFinding) {
    let h28 = session_log("H28-fade");
    let items = plant(
        &h28,
        22,
        |r| put(inline_mut(r), &["ticks"], Data::decimal(2)),
        false,
    );
    let want = found(Mismatch::Decay, &items, 22, "inline.ticks", &[]);
    (items, want)
}

fn demotion_plant() -> (Vec<LogItem>, WrittenFinding) {
    let h15 = session_log("H15-supersession");
    let items = plant(
        &h15,
        44,
        |r| {
            let mut s = stamp(r);
            assert_eq!(s.conclusions.len(), 1);
            s.conclusions.clear();
            r.data = s.to_data();
        },
        false,
    );
    let want = found(
        Mismatch::Demotion,
        &items,
        44,
        "data.conclusions",
        &["demote"],
    );
    (items, want)
}

fn link_plant() -> (Vec<LogItem>, WrittenFinding) {
    let h25 = session_log("H25-link-moved");
    let items = plant(
        &h25,
        16,
        |r| {
            put(
                inline_mut(r),
                &["because"],
                Data::List(vec![Data::text("joint-use")]),
            );
        },
        false,
    );
    let want = found(
        Mismatch::RuleReplay,
        &items,
        16,
        "inline.because",
        &["confirm-by-quote"],
    );
    (items, want)
}

fn set_plant() -> (Vec<LogItem>, WrittenFinding) {
    let h1 = session_log("H1-spine");
    let items = plant(
        &h1,
        18,
        |r| {
            let mut s = stamp(r);
            let standing = s
                .rules
                .iter_mut()
                .find(|x| x.set == "pneuma-rules-standing/0")
                .unwrap();
            standing.hash = format!("sha256:{}", "0".repeat(64));
            r.data = s.to_data();
        },
        false,
    );
    let want = found(
        Mismatch::Unshipped,
        &items,
        18,
        "data.rules",
        &["pneuma-rules-standing/0"],
    );
    (items, want)
}

/// One plant for each check, in `Mismatch::ALL`'s order.
fn plants() -> Vec<(Mismatch, Vec<LogItem>, WrittenFinding)> {
    let all = [
        grade_plant(false),
        decay_plant(),
        demotion_plant(),
        link_plant(),
        set_plant(),
    ];
    Mismatch::ALL
        .into_iter()
        .zip(all)
        .map(|(m, (items, want))| (m, items, want))
        .collect()
}

// --- T20: the writer's logs replay

#[test]
fn t20_every_vector_log_replays_with_no_finding() {
    let mut written = 0;
    for (name, items) in every_log() {
        assert_eq!(findings(&items), [], "{name}");
        // As of any seq.
        let mid = Seq(last(&items).0 / 2);
        assert_eq!(
            verify_written(&fact_log(&items), mid, shipped()).unwrap(),
            [],
            "{name}"
        );
        written += items
            .iter()
            .filter(|i| i.record.kind == Kind::Grade)
            .count();
    }
    assert!(written > 300, "{written}");
}

#[test]
fn t20_each_event_the_fold_writes_replays_to_itself() {
    let sh = shipped();
    let (mut grades, mut links, mut skipped) = (0, 0, 0);
    for case in &cases("sessions.json") {
        let name = name(case);
        let items = log(case);
        let log = fact_log(&items);
        for item in &items {
            let got = replay(&log, item, sh).unwrap();
            match item.record.kind {
                Kind::Grade => grades += 1,
                Kind::Link if got.is_some() => links += 1,
                Kind::Link => {
                    // A proposal, or an earlier pass's confirmation with no
                    // set: not the fold's.
                    skipped += 1;
                    continue;
                }
                _ => {
                    assert_eq!(got, None, "{name} seq {}", item.seq.0);
                    continue;
                }
            }
            let got = got.unwrap();
            let here = format!("{name} seq {}", item.seq.0);
            assert_eq!(got.seq, item.seq, "{here}");
            assert_eq!(got.read, stamp(&item.record).read, "{here}");
            assert_eq!(got.event.as_ref(), Some(&item.record), "{here}");
            assert_eq!(got.finding, None, "{here}");
        }
    }
    assert_eq!((grades, links, skipped), (281, 7, 7));
}

#[test]
fn t20_a_proposal_and_a_fact_are_not_replayed() {
    let sh = shipped();
    let items = session_log("H25-link-moved");
    let log = fact_log(&items);
    // Seq 15 is the idle pass's proposal; seq 1 is a setting.
    assert!(stamp(&items[14].record).rules.is_empty());
    assert_eq!(replay(&log, &items[14], sh).unwrap(), None);
    assert_eq!(items[0].record.kind, Kind::Setting);
    assert_eq!(replay(&log, &items[0], sh).unwrap(), None);
}

// --- T21: each planted error is one finding

#[test]
fn t21_each_planted_error_is_found_once() {
    for (m, items, want) in plants() {
        assert_eq!(want.finding, m);
        assert_eq!(findings(&items), std::slice::from_ref(&want), "{m}");
        // Not before its seq.
        let before = Seq(want.seq.0 - 1);
        assert_eq!(
            verify_written(&fact_log(&items), before, shipped()).unwrap(),
            [],
            "{m}"
        );
        // replay names it too.
        let event = &items[usize::try_from(want.seq.0 - 1).unwrap()];
        let got = replay(&fact_log(&items), event, shipped())
            .unwrap()
            .unwrap();
        assert_eq!(got.finding, Some(want), "{m}");
        assert!(got.event.is_some_and(|e| e != event.record), "{m}");
    }
}

#[test]
fn t21_a_planted_error_the_writer_chained_to_is_found_once() {
    let (items, want) = grade_plant(true);
    assert_eq!(findings(&items), [want]);
    // Replayed alone, against the log as it is, the promotion chained to
    // it differs too: the planted grade is then its record's latest.
    let got = replay(&fact_log(&items), &items[17], shipped())
        .unwrap()
        .unwrap();
    assert_eq!(got.finding.unwrap().field, "inline.event");
}

/// H25's confirmed link at seq 16 with its stamp's one set changed, the
/// link written again after the move chained to it.
fn link_set_plant(set: &str, hash: &str) -> Vec<LogItem> {
    plant(
        &session_log("H25-link-moved"),
        16,
        |r| {
            let mut s = stamp(r);
            assert_eq!(s.rules.len(), 1);
            s.rules[0].set = set.to_string();
            s.rules[0].hash = hash.to_string();
            r.data = s.to_data();
        },
        true,
    )
}

#[test]
fn t21_a_link_stamped_with_another_set_is_found() {
    let sh = shipped();
    // The links set's hash under another version's id: no shipped set.
    let renamed = link_set_plant("pneuma-rules-links/1", sh.links.hash());
    assert_eq!(
        findings(&renamed),
        [found(
            Mismatch::Unshipped,
            &renamed,
            16,
            "data.rules",
            &["pneuma-rules-links/1"]
        )]
    );
    // Another shipped set's own pair: known, but not the set that decides
    // a link, so the replay differs at the stamp's sets.
    let other = link_set_plant(sh.evidence.id(), sh.evidence.hash());
    assert_eq!(
        findings(&other),
        [found(
            Mismatch::RuleReplay,
            &other,
            16,
            "data.rules",
            &["confirm-by-quote"]
        )]
    );
}

/// H1's promotion at seq 18 with the standing set's pair in its stamp
/// changed.
fn standing_pair_plant(set: &str, hash: &str) -> Vec<LogItem> {
    plant(
        &session_log("H1-spine"),
        18,
        |r| {
            let mut s = stamp(r);
            let standing = s
                .rules
                .iter_mut()
                .find(|x| x.set == "pneuma-rules-standing/0")
                .unwrap();
            standing.set = set.to_string();
            standing.hash = hash.to_string();
            r.data = s.to_data();
        },
        false,
    )
}

#[test]
fn t21_a_set_is_known_by_its_id_and_hash_together() {
    let sh = shipped();
    // A renamed id with the shipped hash.
    let renamed = standing_pair_plant("pneuma-rules-standing/1", sh.standing.hash());
    assert_eq!(
        findings(&renamed),
        [found(
            Mismatch::Unshipped,
            &renamed,
            18,
            "data.rules",
            &["pneuma-rules-standing/1"]
        )]
    );
    // A shipped id with another shipped set's hash.
    let swapped = standing_pair_plant(sh.standing.id(), sh.evidence.hash());
    assert_eq!(
        findings(&swapped),
        [found(
            Mismatch::Unshipped,
            &swapped,
            18,
            "data.rules",
            &["pneuma-rules-standing/0"]
        )]
    );
}

/// Reading 25: an age event the log holds for a record in the period
/// holds back another only under the decay set's id and hash together.
/// H47's `expired` at seq 48 holds back the one due again at seq 63; with
/// its stamp naming the decay set by another id or another hash, the one
/// at 63 is due.
#[test]
fn t18_an_age_event_holds_back_another_only_under_the_decay_sets_pair() {
    let sh = shipped();
    let h47 = session_log("H47-demoted-twice");
    let expired_due = |items: &[LogItem]| -> usize {
        let state = State::as_of(&fact_log(items), Seq(63), sh).unwrap();
        let due = state.due_events(state.head_period().unwrap()).unwrap();
        due.iter()
            .filter(|e| {
                e.subject.key == items[47].record.subject.key
                    && matches!(&e.content, Content::Inline(d)
                        if d.get("event").and_then(Data::as_text) == Some("expired"))
            })
            .count()
    };
    assert_eq!(expired_due(&h47), 0);
    let decay = sh.decay.set();
    let pairs = [
        ("pneuma-rules-decay/1".to_string(), decay.hash().to_string()),
        (decay.id().to_string(), sh.evidence.hash().to_string()),
    ];
    for (id, hash) in pairs {
        let items = plant(
            &h47,
            48,
            |r| {
                let mut s = stamp(r);
                let rule = s.rules.iter_mut().find(|x| x.set == decay.id()).unwrap();
                rule.set.clone_from(&id);
                rule.hash.clone_from(&hash);
                r.data = s.to_data();
            },
            true,
        );
        assert_eq!(expired_due(&items), 1, "{id} {hash}");
    }
}

/// A log, the seq of the record to change, the change, and the code and
/// field it is found by.
type Edit<'a> = (
    &'a [LogItem],
    u64,
    Box<dyn Fn(&mut Record)>,
    Mismatch,
    &'a str,
);

#[test]
fn t21_each_field_planted_is_named() {
    let h1 = session_log("H1-spine");
    let h28 = session_log("H28-fade");
    let edits: Vec<Edit> = vec![
        (
            &h1,
            18,
            Box::new(|r| put(inline_mut(r), &["counts", "linked"], Data::decimal(2))),
            Mismatch::Grade,
            "inline.counts.linked",
        ),
        (
            &h1,
            18,
            Box::new(|r| put(inline_mut(r), &["event"], Data::text("restored"))),
            Mismatch::Grade,
            "inline.event",
        ),
        (
            &h1,
            18,
            Box::new(|r| r.prev.clear()),
            Mismatch::Grade,
            "prev",
        ),
        (
            &h1,
            18,
            Box::new(|r| r.at = r.at.replace(":06.000Z", ":07.000Z")),
            Mismatch::Grade,
            "at",
        ),
        (
            &h1,
            18,
            Box::new(|r| put(&mut r.data, &["period"], Data::decimal(5197))),
            Mismatch::Grade,
            "data.period",
        ),
        (
            &h1,
            19,
            Box::new(|r| put(&mut r.data, &["read"], Data::decimal(0))),
            Mismatch::Grade,
            "data.read",
        ),
        (
            &h1,
            19,
            Box::new(|r| put(&mut r.data, &["read"], Data::decimal(19))),
            Mismatch::Grade,
            "data.read",
        ),
        (
            &h1,
            18,
            Box::new(|r| put(&mut r.data, &["engine"], Data::List(Vec::new()))),
            Mismatch::Grade,
            "data.engine",
        ),
        (
            &h28,
            21,
            Box::new(|r| put(inline_mut(r), &["event"], Data::text("expired"))),
            Mismatch::Decay,
            "inline.event",
        ),
    ];
    for (items, seq, edit, m, field) in edits {
        let planted = plant(items, seq, edit, false);
        let want = found(m, &planted, seq, field, &[]);
        assert_eq!(findings(&planted), [want], "{field} at {seq}");
    }
    // Read at seq 16, in its batch with seq 17, the promotion is the event
    // the fold lists there: a stamp is checked at the seq it names.
    let planted = plant(
        &h1,
        18,
        |r| put(&mut r.data, &["read"], Data::decimal(16)),
        false,
    );
    assert_eq!(findings(&planted), []);
}

#[test]
fn t21_an_event_none_is_due_for_is_found() {
    let h1 = session_log("H1-spine");
    let h28 = session_log("H28-fade");
    let h25 = session_log("H25-link-moved");
    let cases = [
        (&h1, 18, Mismatch::Grade),
        (&h28, 27, Mismatch::Decay),
        (&h25, 16, Mismatch::RuleReplay),
    ];
    for (items, seq, m) in cases {
        let rec = items[usize::try_from(seq - 1).unwrap()].record.clone();
        let rules: Vec<String> = if m == Mismatch::RuleReplay {
            stamp(&rec)
                .conclusions
                .into_iter()
                .flat_map(|c| c.rules)
                .collect()
        } else {
            Vec::new()
        };
        let planted = append(items, rec);
        let end = planted.last().unwrap();
        let want = WrittenFinding {
            finding: m,
            seq: end.seq,
            subject: end.record.subject.key.clone(),
            field: NOTHING_DUE.to_string(),
            rules,
        };
        assert_eq!(findings(&planted), std::slice::from_ref(&want), "{m}");
        let got = replay(&fact_log(&planted), end, shipped())
            .unwrap()
            .unwrap();
        assert_eq!(got.event, None);
        assert_eq!(got.finding, Some(want));
    }
}

#[test]
fn t21_three_planted_errors_in_one_log_are_three_findings() {
    let h1 = session_log("H1-spine");
    let items = plant(
        &h1,
        6,
        |r| put(inline_mut(r), &["ticks"], Data::decimal(1)),
        false,
    );
    let items = plant(
        &items,
        12,
        |r| put(inline_mut(r), &["counts", "adaptation"], Data::decimal(2)),
        true,
    );
    let items = plant(
        &items,
        19,
        |r| put(&mut r.data, &["period"], Data::decimal(5199)),
        false,
    );
    let want = [
        found(Mismatch::Grade, &items, 6, "inline.ticks", &[]),
        found(Mismatch::Grade, &items, 12, "inline.counts.adaptation", &[]),
        found(Mismatch::Grade, &items, 19, "data.period", &[]),
    ];
    assert_eq!(findings(&items), want);
}

#[test]
fn t21_a_finding_reads_as_its_code_seq_subject_and_field() {
    let (_, want) = demotion_plant();
    assert_eq!(
        want.to_string(),
        format!(
            "demotion-mismatch at seq 44, {}: data.conclusions (demote)",
            want.subject
        )
    );
    let (_, want) = grade_plant(false);
    assert_eq!(
        want.to_string(),
        format!("grade-mismatch at seq 12, {}: inline.grade", want.subject)
    );
}

// --- T22: removal

#[test]
fn t22_each_check_left_out_loses_its_finding() {
    let sh = shipped();
    for (m, items, want) in plants() {
        let log = fact_log(&items);
        let at = last(&items);
        for other in Mismatch::ALL {
            let got = verify_written_without(&log, at, sh, other).unwrap();
            if other != m {
                assert_eq!(got, std::slice::from_ref(&want), "{m} without {other}");
                continue;
            }
            assert!(got.iter().all(|f| f.finding != m), "{m}: {got:?}");
            // A standing conclusion is then a grade's difference, and an
            // unshipped set a difference of its stamp's rules.
            let still = match m {
                Mismatch::Demotion => vec![WrittenFinding {
                    finding: Mismatch::Grade,
                    rules: Vec::new(),
                    ..want.clone()
                }],
                Mismatch::Unshipped => vec![WrittenFinding {
                    finding: Mismatch::Grade,
                    rules: Vec::new(),
                    ..want.clone()
                }],
                _ => Vec::new(),
            };
            assert_eq!(got, still, "{m}");
        }
    }
}

// --- T23: what replay refuses

#[test]
fn t23_replay_refuses_an_event_that_is_not_its_id() {
    let sh = shipped();
    let items = session_log("H1-spine");
    let mut wrong = items[17].clone();
    wrong.id = items[16].id.clone();
    let got = replay(&fact_log(&items), &wrong, sh).unwrap_err();
    assert_eq!(got.error, StateError::BadRecord);
    assert_eq!(got.seq, Some(Seq(18)));
}

#[test]
fn t23_an_event_read_past_the_log_given_is_not_replayed() {
    let sh = shipped();
    let items = session_log("H1-spine");
    // The log given ends before seq 17, which the promotion reads at.
    let short = fact_log(&items[..15]);
    assert_eq!(short.upto(Seq(17)).len(), 15);
    let got = replay(&short, &items[17], sh).unwrap().unwrap();
    assert_eq!(got.event, None);
    assert_eq!(
        got.finding,
        Some(found(Mismatch::Grade, &items, 18, "data.read", &[]))
    );
}

#[test]
fn t23_verify_written_refuses_a_log_the_fold_refuses() {
    let sh = shipped();
    let mut checked = Vec::new();
    let all = cases("refused.json");
    for case in &all {
        let name = name(case);
        let items = log(case);
        // The fact log takes the logs whose seqs rise, times do not fall
        // and ids are their records'; the fold refuses each one's last
        // item, for a gap in the seqs or for what it names.
        let mut facts = pneuma_profile::MemFactLog::new();
        if case["input"].get("now").is_some()
            || items.iter().any(|i| facts.push(i.clone()).is_err())
        {
            continue;
        }
        let got = verify_written(&facts, last(&items), sh).unwrap_err();
        assert_eq!(got.error.code(), case["error"].as_str().unwrap(), "{name}");
        assert_eq!(got.seq, Some(last(&items)), "{name}");
        checked.push(name);
    }
    assert_eq!(
        checked,
        [
            "Q1-seq-gap",
            "Q3-unknown",
            "Q3-kind",
            "Q3-claim-before-default",
            "Q4-use",
            "Q4-witness",
            "Q5-contradiction",
            "Q5-model-claim",
            "Q5-claim-also",
            "Q5-default-also",
        ]
    );
}

/// A copy of a log with the record now at `seq`, as the vectors wrote
/// it, appended at the end a second after the last item, read where it was.
fn relogged(items: &[LogItem], original: &[LogItem], seq: u64) -> Vec<LogItem> {
    let end = items.last().unwrap();
    let mut out = items.to_vec();
    out.push(LogItem {
        seq: Seq(end.seq.0 + 1),
        received_at: Timestamp {
            secs: end.received_at.secs + 1,
            nanos: end.received_at.nanos,
        },
        ..original[usize::try_from(seq - 1).unwrap()].clone()
    });
    out
}

#[test]
fn t21_a_planted_error_whose_replay_is_logged_later_is_found() {
    // H1's first write at seq 12 changed, and the event as the writer
    // wrote it logged again at the end, read where it was. A fold holds a
    // record once, so the planted event is folded as written, and each
    // later `prev` that names the replay names it: a plant that changes
    // no grade is one finding, and the event logged again another, with
    // nothing due in its place.
    let h1 = session_log("H1-spine");
    let items = plant(
        &h1,
        12,
        |r| put(&mut r.data, &["period"], Data::decimal(5197)),
        false,
    );
    let items = relogged(&items, &h1, 12);
    let end = items.last().unwrap();
    let again = WrittenFinding {
        finding: Mismatch::Grade,
        seq: end.seq,
        subject: end.record.subject.key.clone(),
        field: NOTHING_DUE.to_string(),
        rules: Vec::new(),
    };
    assert_eq!(
        findings(&items),
        [
            found(Mismatch::Grade, &items, 12, "data.period", &[]),
            again.clone()
        ]
    );
    // A planted grade is folded as written too, so the promotion after it,
    // read from the planted grade, differs as well: three findings, and no
    // refusal of a log the fold takes.
    let (items, want) = grade_plant(false);
    let items = relogged(&items, &h1, 12);
    assert_eq!(
        findings(&items),
        [
            want,
            found(Mismatch::Grade, &items, 18, "inline.event", &[]),
            again
        ]
    );
    // The promotion after the plant, chained to the planted write as a
    // writer that chains to what it logged would, and logged again at the
    // end as the writer wrote it. Chained to the replay at seq 12, it is
    // the promotion logged again, so it is folded as written, by its own
    // id: one finding at seq 12, and the promotion logged again nothing
    // due, in a log the fold takes.
    let items = plant(
        &h1,
        12,
        |r| put(&mut r.data, &["period"], Data::decimal(5197)),
        true,
    );
    let items = relogged(&items, &h1, 18);
    assert_eq!(items[17].record.prev, [items[11].id.clone()]);
    assert_eq!(items.last().unwrap().id, h1[17].id);
    let mut fold = State::new(shipped());
    for item in &items {
        fold.apply(item).unwrap();
    }
    let end = items.last().unwrap();
    assert_eq!(
        findings(&items),
        [
            found(Mismatch::Grade, &items, 12, "data.period", &[]),
            WrittenFinding {
                finding: Mismatch::Grade,
                seq: end.seq,
                subject: end.record.subject.key.clone(),
                field: NOTHING_DUE.to_string(),
                rules: Vec::new(),
            }
        ]
    );
}
