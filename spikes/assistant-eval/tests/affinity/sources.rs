//! E60-T06. Capture the cut once. Map the vault's record ids back to
//! script offsets by exact reply bytes, never by class or task.
use super::*;
use pneuma_capture::{ActKind, Flag, HookEvent};
use pneuma_lasting_facts::axes::{Axes, Predicate, Query, Snapshot, Subject};
use pneuma_lasting_facts::place_question::InScope;
use pneuma_profile::{FactLog, Kind, RecordId, Seq};
use pneuma_recall::TextSource;
use std::cmp::Reverse;
use std::time::{Duration, Instant};
use world::{caller, chat, session, Texts, World, ELSEWHERE, HERE};

pub(super) const PROMPT: &str = "details";

pub(super) fn reply(item: &Item) -> String {
    let verb = match item.predicate {
        "works-at" => "works at",
        "visits" => "visits",
        other => panic!("unsupported statement predicate {other}"),
    };
    format!(
        "From day {}, {} {verb} {}.",
        item.day, item.subject, item.value
    )
}

#[derive(Default, Debug)]
pub(super) struct Costs {
    pub(super) capture: Duration,
    pub(super) snapshot: Duration,
    pub(super) ordinary: Duration,
    pub(super) axes: Duration,
}

fn capture(items: &[Item], day: u64) -> (World, BTreeMap<RecordId, usize>) {
    let mut w = World::new();
    let mut sources = BTreeMap::new();
    let mut order: Vec<_> = items
        .iter()
        .enumerate()
        .filter(|(_, item)| item.day <= day)
        .collect();
    order.sort_by_key(|&(i, item)| (item.day, i));
    for (i, item) in order {
        let reply = reply(item);
        let name = format!("source-{i}");
        let project = if item.standing == Standing::Elsewhere {
            ELSEWHERE
        } else {
            HERE
        };
        let written = w.events_in(project, chat(&name, PROMPT, &reply));
        // The capturer also writes the prompt, a follow-up and events.
        // Locate the one statement among this chat's new receipts only.
        let mut replies = written.into_iter().filter(|id| {
            w.state.record(id).is_some_and(|r| r.kind == Kind::Turn)
                && Texts(w.vault())
                    .parts(id)
                    .unwrap()
                    .is_some_and(|parts| parts.iter().any(|(_, text)| text == &reply))
        });
        let id = replies.next().expect("missing captured statement");
        assert!(replies.next().is_none());
        assert!(sources.insert(id.clone(), i).is_none());
        match item.standing {
            Standing::Active | Standing::Elsewhere => {}
            Standing::Tainted => {
                w.events(vec![HookEvent::TurnFlagged(Flag {
                    session: session(&name),
                    record: id,
                })]);
            }
            Standing::Withdrawn => w.act(&id, ActKind::Withdraw).unwrap(),
            Standing::Erased => w.erase(&id),
        }
    }
    (w, sources)
}

pub(super) fn read(items: &[Item], day: u64, qs: &[Question]) -> Cut {
    timed(items, day, qs).0
}

/// Capture includes indexing and mapping the scripted replies. Snapshot
/// includes verification, resolution, axis construction and mapping rows.
/// Each lookup includes projection into script offsets and ordering.
pub(super) fn timed(items: &[Item], day: u64, qs: &[Question]) -> (Cut, Costs) {
    let start = Instant::now();
    let (w, sources) = capture(items, day);
    let mut costs = Costs {
        capture: start.elapsed(),
        ..Costs::default()
    };
    let v = w.vault();
    let log = v.facts();
    let grades = w.state.records().to_vec();
    let head = log.upto(Seq(u64::MAX)).len();
    // Exclude other projects before resolving replacements and ties.
    let start = Instant::now();
    let scope = InScope {
        index: &w.ix,
        scope: caller(HERE).read_scope(),
        verify: v,
    };
    assert_eq!(w.ix.seq(), w.state.head());
    let snapshot = Snapshot::read(log, &w.state, &Texts(v), &scope, v.term_key(), &[]).unwrap();
    let rows = snapshot.on(day).unwrap();
    let axes = Axes::new(&rows);
    let offsets: Vec<_> = rows
        .all()
        .iter()
        .map(|row| {
            let fact = &row.claim.fact;
            assert_eq!(fact.rests_on.len(), 1);
            let i = sources[&fact.rests_on[0].record];
            let item = &items[i];
            assert_eq!(item.standing, Standing::Active);
            assert_eq!(row.claim.from, Some(item.day));
            assert_eq!(fact.subject, item.subject);
            assert_eq!(fact.predicate, item.predicate);
            assert_eq!(fact.value, item.value);
            i
        })
        .collect();
    let current = offsets.iter().copied().collect();
    costs.snapshot = start.elapsed();
    let reads = qs
        .iter()
        .map(|q| {
            // Ordinary recall keeps its own ordering and exposure to old
            // versions. Only the shared answer check can use current.
            let start = Instant::now();
            let ordinary = w
                .shipped(&q.words)
                .iter()
                .filter_map(|id| sources.get(id).copied())
                .collect::<Vec<_>>();
            costs.ordinary += start.elapsed();
            assert!(ordinary
                .iter()
                .all(|&i| items[i].standing != Standing::Elsewhere));
            let start = Instant::now();
            let predicate = Predicate::of(q.predicate).expect("unknown question predicate");
            let query = Query {
                subject: q.subject.as_deref().map(|name| {
                    let id = Subject::of(v.term_key(), name);
                    id..=id
                }),
                predicate: Some(predicate..=predicate),
                day: Some(0..=day),
                place: None,
            };
            let mut found: Vec<_> = axes
                .find(&query)
                .into_iter()
                .map(|row| offsets[row])
                .collect();
            found.sort_unstable_by_key(|&i| Reverse((items[i].day, i)));
            costs.axes += start.elapsed();
            Read {
                ordinary,
                axes: found,
            }
        })
        .collect();
    assert_eq!(w.state.records(), grades);
    assert_eq!(log.upto(Seq(u64::MAX)).len(), head);
    (Cut { current, reads }, costs)
}

fn statement(name: &str, day: u64, value: &str, standing: Standing) -> Item {
    Item {
        class: Class {
            domain: "town",
            theme: "jobs",
        },
        role: 1,
        subject: name.into(),
        predicate: "works-at",
        value: value.into(),
        day,
        brief: "offices".into(),
        standing,
    }
}

fn question(subject: Option<&str>, words: &str) -> Question {
    Question {
        class: Class {
            domain: "map",
            theme: "sites",
        },
        role: 2,
        subject: subject.map(str::to_owned),
        predicate: "works-at",
        words: words.into(),
        brief: "unrelated".into(),
    }
}

#[test]
fn a_replacement_then_a_same_day_conflict_change_the_checked_cut_only() {
    let items = [
        statement("Al", 3, "Maple", Standing::Active),
        statement("Al", 1, "Pine", Standing::Active),
        statement("Al", 5, "Elm", Standing::Active),
        statement("Al", 5, "Ash", Standing::Active),
    ];
    let qs = [question(Some("Al"), "Pine"), question(None, "Maple")];
    let before = read(&items, 2, &qs);
    assert_eq!(before.current, BTreeSet::from([1]));
    assert_eq!(before.reads[0].ordinary, [1]);
    assert_eq!(before.reads[0].axes, [1]);
    assert!(before.reads[1].ordinary.is_empty());
    let after = read(&items, 4, &qs);
    assert_eq!(after.current, BTreeSet::from([0]));
    assert_eq!(after.reads[0].ordinary, [1]);
    assert_eq!(after.reads[0].axes, [0]);
    assert_eq!(after.reads[1].ordinary, [0]);
    let conflict = read(&items, 5, &qs);
    assert!(conflict.current.is_empty());
    assert!(conflict.reads.iter().all(|r| r.axes.is_empty()));
    assert_eq!(conflict.reads[1].ordinary, [0]);
}

#[test]
fn other_projects_taint_withdrawal_and_erasure_cannot_supply_or_replace_a_fact() {
    let items = [
        statement("Al", 1, "Pine", Standing::Active),
        statement("Al", 2, "Elm", Standing::Elsewhere),
        statement("Al", 3, "Oak", Standing::Tainted),
        statement("Al", 4, "Maple", Standing::Withdrawn),
        statement("Al", 5, "Ash", Standing::Erased),
    ];
    let qs = [
        question(None, "Elm"),
        question(None, "Maple"),
        question(None, "Ash"),
        question(None, "Pine"),
    ];
    let cut = read(&items, 5, &qs);
    assert_eq!(cut.current, BTreeSet::from([0]));
    assert!(cut.reads.iter().all(|r| r.axes == [0]));
    assert!(cut.reads[..3].iter().all(|r| r.ordinary.is_empty()));
    assert_eq!(cut.reads[3].ordinary, [0]);
}

#[test]
fn axes_use_exact_subject_predicate_and_recent_order_without_task_hints() {
    let mut visit = statement("Al", 6, "Bay", Standing::Active);
    visit.predicate = "visits";
    let items = [
        statement("Al", 5, "Pine", Standing::Active),
        statement("al", 2, "Birch", Standing::Active),
        statement("Bo", 5, "Oak", Standing::Active),
        visit,
    ];
    let mut qs = [
        question(None, "Bay"),
        question(Some("Al"), "Bay"),
        question(Some("al"), "Bay"),
        question(None, "Bay"),
    ];
    qs[3].predicate = "visits";
    let cut = read(&items, 6, &qs);
    assert_eq!(cut.current, BTreeSet::from([0, 1, 2, 3]));
    assert!(cut.reads.iter().all(|r| r.ordinary == [3]));
    assert_eq!(cut.reads[0].axes, [2, 0, 1]);
    assert_eq!(cut.reads[1].axes, [0]);
    assert_eq!(cut.reads[2].axes, [1]);
    assert_eq!(cut.reads[3].axes, [3]);
}
