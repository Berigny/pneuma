//! E65-T01. Measure changes to ordered postings after a fresh scoped read.

use super::{
    exact, joint_fact, percentiles, place_words, record, scripted, union, At, BySubject, Path,
    Predicate, Probe, Query, Reader, Rows, Snapshot, Subject, Texts, World,
};
use crate::harness::{caller, chat, session, ELSEWHERE, HERE, PERSON};
use pneuma_capture::{ActKind, Flag, HookEvent};
use pneuma_grade::RecallState;
use pneuma_lasting_facts::axes::Row;
use pneuma_lasting_facts::derived::{Fact, Proposer, Sources};
use pneuma_lasting_facts::valid_time::{self, Known, Outcome, Question, DATED};
use pneuma_profile::{Actor, Content, Data, FactLog, Kind, Record, RecordId, Seq, SubjectType};
use pneuma_recall::{recall, RecallError, Reply, Scope, Verifier};
use pneuma_state::State;
use pneuma_store::Clock;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::hint::black_box;
use std::ops::RangeInclusive;
use std::time::Instant;

const DAY: u64 = 10;

struct Gate<'a> {
    world: &'a World,
    scope: Scope,
    checks: Cell<usize>,
}

impl<'a> Gate<'a> {
    fn new(world: &'a World) -> Self {
        assert_eq!(world.ix.seq(), world.state.head());
        Self {
            world,
            scope: caller(HERE).read_scope(),
            checks: Cell::new(0),
        }
    }
}

impl Verifier for Gate<'_> {
    fn verified(&self, id: &RecordId) -> Result<bool, RecallError> {
        if !self
            .world
            .ix
            .doc(id)
            .is_some_and(|doc| doc.scope == self.scope)
            || !self.world.state.record(id).is_some_and(|v| {
                v.state == RecallState::In && !v.withdrawn && !v.tainted && !v.erased
            })
        {
            return Ok(false);
        }
        self.checks.set(self.checks.get() + 1);
        self.world.vault().verified(id)
    }
}

fn read<'a>(w: &'a World, gate: &'a Gate<'_>, proposals: &[(Fact, Proposer)]) -> Snapshot<'a> {
    let v = w.vault();
    Snapshot::read(
        v.facts(),
        &w.state,
        &Texts(v),
        gate,
        v.term_key(),
        proposals,
    )
    .unwrap()
}

// The only cross-cut storage is layout metadata. Live slot numbers
// stay fixed across edits and are recycled after retirement.
struct Entry {
    slot: usize,
    places: Vec<u16>,
    subject: Subject,
    predicate: Predicate,
    day: Option<u64>,
}

impl Entry {
    fn new(row: &Row, slot: usize) -> Self {
        Self {
            slot,
            places: row.places.iter().map(|p| p.number()).collect(),
            subject: row.subject,
            predicate: row.predicate,
            day: row.claim.from,
        }
    }
}

#[derive(Default)]
struct Index {
    entries: BTreeMap<Box<str>, Entry>,
    vacant: Vec<usize>,
    slots: usize,
    places: Vec<(u16, usize)>,
    subjects: Vec<(Subject, usize)>,
    predicates: Vec<(Predicate, usize)>,
    days: Vec<(u64, usize)>,
}

struct Delta<'a> {
    removed: Vec<Box<str>>,
    inserted: Vec<(usize, &'a Row)>,
    moved: Vec<&'a Row>,
    offsets: Vec<Option<usize>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Changes {
    removed: usize,
    inserted: usize,
    moved: usize,
    posting_edits: usize,
}

impl Index {
    // The checked table and the previous identities are in claim-id order.
    // Finding changes and rebinding offsets takes a full merge each cut.
    fn discover<'a>(&self, rows: &'a [Row]) -> Delta<'a> {
        let mut d = Delta {
            removed: Vec::new(),
            inserted: Vec::new(),
            moved: Vec::new(),
            offsets: vec![None; self.slots],
        };
        let mut old = self.entries.iter().peekable();
        for (offset, row) in rows.iter().enumerate() {
            while old
                .peek()
                .is_some_and(|(id, _)| id.as_ref() < row.id.as_str())
            {
                d.removed.push(old.next().unwrap().0.clone());
            }
            if let Some((_, e)) = old.next_if(|(id, _)| id.as_ref() == row.id.as_str()) {
                assert_eq!(
                    (e.subject, e.predicate, e.day),
                    (row.subject, row.predicate, row.claim.from)
                );
                d.offsets[e.slot] = Some(offset);
                if !row
                    .places
                    .iter()
                    .map(|p| p.number())
                    .eq(e.places.iter().copied())
                {
                    d.moved.push(row);
                }
            } else {
                d.inserted.push((offset, row));
            }
        }
        d.removed.extend(old.map(|(id, _)| id.clone()));
        d
    }

    fn apply(&mut self, d: Delta<'_>) -> (Vec<Option<usize>>, Changes) {
        let Delta {
            removed,
            inserted,
            moved,
            mut offsets,
        } = d;
        let mut changes = Changes {
            removed: removed.len(),
            inserted: inserted.len(),
            moved: moved.len(),
            ..Changes::default()
        };
        for id in removed {
            let e = self.entries.remove(&id).unwrap();
            for p in &e.places {
                remove(&mut self.places, (*p, e.slot));
            }
            remove(&mut self.subjects, (e.subject, e.slot));
            remove(&mut self.predicates, (e.predicate, e.slot));
            if let Some(day) = e.day {
                remove(&mut self.days, (day, e.slot));
            }
            changes.posting_edits += e.places.len() + 2 + usize::from(e.day.is_some());
            self.vacant.push(e.slot);
        }
        for row in moved {
            let e = self.entries.get_mut(row.id.as_str()).unwrap();
            let new: Vec<_> = row.places.iter().map(|p| p.number()).collect();
            for &p in &e.places {
                if new.binary_search(&p).is_err() {
                    remove(&mut self.places, (p, e.slot));
                    changes.posting_edits += 1;
                }
            }
            for &p in &new {
                if e.places.binary_search(&p).is_err() {
                    insert(&mut self.places, (p, e.slot));
                    changes.posting_edits += 1;
                }
            }
            e.places = new;
        }
        for (offset, row) in inserted {
            let slot = self.vacant.pop().unwrap_or_else(|| {
                let slot = self.slots;
                self.slots += 1;
                offsets.push(None);
                slot
            });
            let e = Entry::new(row, slot);
            for p in &e.places {
                insert(&mut self.places, (*p, slot));
            }
            insert(&mut self.subjects, (e.subject, slot));
            insert(&mut self.predicates, (e.predicate, slot));
            if let Some(day) = e.day {
                insert(&mut self.days, (day, slot));
            }
            changes.posting_edits += e.places.len() + 2 + usize::from(e.day.is_some());
            offsets[slot] = Some(offset);
            assert!(self.entries.insert(row.id.as_str().into(), e).is_none());
        }
        (offsets, changes)
    }

    fn refresh<'i, 'r>(&'i mut self, rows: &'r Rows<'r>) -> (Bound<'i, 'r>, Changes, [u128; 2]) {
        let start = Instant::now();
        let delta = self.discover(rows.all());
        let discovery = start.elapsed().as_nanos();
        let start = Instant::now();
        let (offsets, changes) = self.apply(delta);
        let maintenance = start.elapsed().as_nanos();
        (
            Bound {
                index: self,
                rows,
                offsets,
            },
            changes,
            [discovery, maintenance],
        )
    }
}

fn insert<T: Ord>(order: &mut Vec<T>, key: T) {
    let at = order.binary_search(&key).unwrap_err();
    order.insert(at, key);
}

fn remove<T: Ord>(order: &mut Vec<T>, key: T) {
    let at = order.binary_search(&key).unwrap();
    order.remove(at);
}

fn between<'a, T: Ord>(order: &'a [(T, usize)], b: &RangeInclusive<T>) -> &'a [(T, usize)] {
    if b.is_empty() {
        return &[];
    }
    let first = order.partition_point(|(p, _)| p < b.start());
    let end = order.partition_point(|(p, _)| p <= b.end());
    &order[first..end]
}

fn place_bounds(at: At) -> RangeInclusive<u16> {
    match at {
        At::Exactly(p) => exact(p.number()),
        At::Under(p) => p.range(),
    }
}

fn within(
    row: &Row,
    place: Option<&RangeInclusive<u16>>,
    day: Option<&RangeInclusive<u64>>,
) -> bool {
    place.is_none_or(|b| row.places.iter().any(|p| b.contains(&p.number())))
        && day.is_none_or(|b| row.claim.from.is_some_and(|d| b.contains(&d)))
}

struct Bound<'i, 'r> {
    index: &'i Index,
    rows: &'r Rows<'r>,
    offsets: Vec<Option<usize>>,
}

impl Bound<'_, '_> {
    fn find(&self, q: &Query) -> Vec<usize> {
        enum Slice<'a> {
            Place(&'a [(u16, usize)]),
            Subject(&'a [(Subject, usize)]),
            Predicate(&'a [(Predicate, usize)]),
            Day(&'a [(u64, usize)]),
        }
        let p = q.place.map(place_bounds);
        let index = self.index;
        let slices = [
            p.as_ref()
                .map(|b| between(&index.places, b))
                .map(|s| (s.len(), Slice::Place(s))),
            q.subject
                .as_ref()
                .map(|b| between(&index.subjects, b))
                .map(|s| (s.len(), Slice::Subject(s))),
            q.predicate
                .as_ref()
                .map(|b| between(&index.predicates, b))
                .map(|s| (s.len(), Slice::Predicate(s))),
            q.day
                .as_ref()
                .map(|b| between(&index.days, b))
                .map(|s| (s.len(), Slice::Day(s))),
        ];
        let Some((_, seed)) = slices.into_iter().flatten().min_by_key(|(len, _)| *len) else {
            return (0..self.rows.all().len()).collect();
        };
        let place = p.as_ref().filter(|_| !matches!(seed, Slice::Place(_)));
        let subject = q
            .subject
            .as_ref()
            .filter(|_| !matches!(seed, Slice::Subject(_)));
        let predicate = q
            .predicate
            .as_ref()
            .filter(|_| !matches!(seed, Slice::Predicate(_)));
        let day = q.day.as_ref().filter(|_| !matches!(seed, Slice::Day(_)));
        let kept = |slot: usize| {
            let id = self.offsets[slot].unwrap();
            let row = &self.rows.all()[id];
            (within(row, place, day)
                && subject.is_none_or(|b| b.contains(&row.subject))
                && predicate.is_none_or(|b| b.contains(&row.predicate)))
            .then_some(id)
        };
        fn gather<T>(slice: &[(T, usize)], keep: impl Fn(usize) -> Option<usize>) -> Vec<usize> {
            slice.iter().filter_map(|&(_, slot)| keep(slot)).collect()
        }
        let mut ids = match seed {
            Slice::Place(s) => gather(s, kept),
            Slice::Subject(s) => gather(s, kept),
            Slice::Predicate(s) => gather(s, kept),
            Slice::Day(s) => gather(s, kept),
        };
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    fn payload_bytes(&self) -> usize {
        let i = self.index;
        let postings = i.places.len() * 10
            + i.subjects.len() * 40
            + i.predicates.len() * 12
            + i.days.len() * 16;
        let directory = i
            .entries
            .iter()
            .map(|(id, e)| id.len() + 8 + 32 + 4 + 9 + 2 * e.places.len())
            .sum::<usize>();
        postings + directory + i.vacant.len() * 8 + self.offsets.len() * 9 + 8
    }
}

// Same two orders and routing as the E64 alternative. The E64 adapter
// lives in a sibling test module and its items are private.
struct TwoKeys<'a> {
    by_subject: BySubject<'a>,
    predicates: Vec<(Predicate, usize)>,
}

impl<'a> TwoKeys<'a> {
    fn new(rows: &'a Rows<'a>) -> Self {
        let by_subject = BySubject::new(rows);
        let mut predicates: Vec<_> = rows
            .all()
            .iter()
            .enumerate()
            .map(|(id, r)| (r.predicate, id))
            .collect();
        predicates.sort_unstable();
        Self {
            by_subject,
            predicates,
        }
    }

    fn find(&self, q: &Query) -> Vec<usize> {
        if q.subject.is_some() {
            return self.by_subject.find(q);
        }
        let rows = self.by_subject.rows;
        let Some(b) = &q.predicate else {
            return rows.filter(q);
        };
        let place = q.place.map(place_bounds);
        let mut ids: Vec<_> = between(&self.predicates, b)
            .iter()
            .filter_map(|&(_, id)| {
                if place.is_none() && q.day.is_none()
                    || within(&rows.all()[id], place.as_ref(), q.day.as_ref())
                {
                    Some(id)
                } else {
                    None
                }
            })
            .collect();
        if b.start() != b.end() {
            ids.sort_unstable();
        }
        ids
    }
}

enum Layout<'i, 'r> {
    Existing(Reader<'r>),
    Incremental(Bound<'i, 'r>),
    TwoKeys(TwoKeys<'r>),
}

impl Layout<'_, '_> {
    fn run(&self, p: &Probe) -> Vec<usize> {
        if let Self::Existing(r) = self {
            return r.run(p);
        }
        let find = |q: &Query| match self {
            Self::Incremental(r) => r.find(q),
            Self::TwoKeys(r) => r.find(q),
            Self::Existing(_) => unreachable!(),
        };
        match p {
            Probe::One(q) => find(q),
            Probe::Union(qs) => union(qs, find),
        }
    }

    fn payload_bytes(&self) -> usize {
        match self {
            Self::Existing(r) => r.payload_bytes(),
            Self::Incremental(r) => r.payload_bytes(),
            Self::TwoKeys(r) => r.by_subject.payload_bytes() + 12 * r.predicates.len(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Start,
    Append,
    OutOfScope,
    Use,
    Duplicate,
    NewUse,
    Place,
    ExtraSupport,
    ReplaceSupport,
    PairWithdraw,
    PairRestore,
    DissentHidden,
    Dissent,
    Correct,
    Taint,
    Erase,
    Age,
    Replay,
}

const OLD: &str = "From day 1, Mira lives in Cove.";
const BRIN: &str = "Brin works at Dock.";
const OTHER_BRIN: &str = "Brin works at Dock. The appointment is set.";
const DISSENT: &str = "From day 1, Mira lives in Bay.";
const CORRECTION: &str = "From day 4, Mira lives in Elm.";

fn use_record(w: &World) -> Record {
    let now = w.clock.now();
    let found = recall(
        &w.ix,
        &w.state,
        w.vault(),
        &pneuma_recall::Query::new("Brin Dock"),
        &caller(HERE),
        now,
    )
    .unwrap();
    let Reply::Answered(answer) = found else {
        panic!("use requires a recall answer")
    };
    assert!(!answer.answer.hits.is_empty());
    answer.use_fact.record
}

fn write_use(w: &mut World, used: &Record, duplicate: bool) {
    let before = w.state.head();
    let records = w
        .vault
        .as_mut()
        .unwrap()
        .append_events(std::slice::from_ref(used))
        .unwrap();
    let [receipt] = records.as_slice() else {
        panic!("one use receipt")
    };
    assert_eq!(receipt.duplicate, duplicate);
    w.catch_up();
    let head = w.state.head();
    let (id, _) = pneuma_profile::seal(used).unwrap();
    assert!(w.vault().verified(&id).unwrap());
    assert_eq!(receipt.reference, id.as_str());
    let items = w.vault().facts().upto(head);
    assert!(items.iter().any(|item| item.id == id
        && item.seq == Seq(receipt.seq)
        && item.record.kind == Kind::Use));
    if duplicate {
        assert_eq!(head, before);
        assert_eq!(items.last().unwrap().id, id);
    } else {
        assert_eq!(head, Seq(before.0 + 1));
        assert_eq!(head, Seq(receipt.seq));
    }
}

fn move_to_actions(w: &mut World, id: &RecordId) {
    let place = pneuma_place::DefaultPlace::of_mode(pneuma_lattice::Mode::Actions).place;
    let claim = Record {
        kind: Kind::PlaceClaim,
        subject: pneuma_profile::Subject {
            kind: SubjectType::Record,
            key: id.to_string(),
        },
        actor: Actor::Human { id: PERSON.into() },
        at: pneuma_profile::deterministic_at(w.clock.now(), &[]),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("address", Data::List(vec![Data::text(place.to_string())])),
            ("also", Data::set([])),
        ])),
        data: Data::Map(Default::default()),
    };
    w.vault.as_mut().unwrap().append_events(&[claim]).unwrap();
    w.catch_up();
    assert_eq!(
        w.state.record(id).unwrap().place.as_ref().unwrap().place,
        place.to_string()
    );
}

fn scenario(
    groups: usize,
    repeated: bool,
    mut visit: impl FnMut(&World, Step, &[(Fact, Proposer)]),
) {
    let mut w = World::new();
    if repeated {
        for i in 0..groups {
            let reply = (0..24)
                .map(|n| {
                    let lead = if n % 3 == 0 {
                        String::new()
                    } else {
                        format!("From day {}, ", n % 9)
                    };
                    let verb = match n % 16 {
                        14 => "lives in Dell",
                        15 => "works at Pine",
                        _ => "visits Cove",
                    };
                    format!("{lead}Name{n} {verb}.")
                })
                .collect::<Vec<_>>()
                .join(" ");
            record(
                &mut w,
                &format!("repeated{i}"),
                &format!("{reply} Batch{i} complete."),
            );
        }
    } else {
        scripted(&mut w, groups, true);
    }
    record(&mut w, "old", OLD);
    let brin = record(&mut w, "brin", BRIN);
    let lio = record(&mut w, "lio", "Lio visits Pine.");
    let gone = record(&mut w, "gone", "Tavi was born in Quay.");
    let joint = joint_fact(&mut w);
    let other = joint.rests_on[1].record.clone();
    let proposals = [(joint, Proposer::Code)];
    visit(&w, Step::Start, &proposals);
    record(&mut w, "new", "From day 2, Neri leaves Rock.");
    visit(&w, Step::Append, &proposals);
    let here = w.memory.take();
    w.events_in(
        ELSEWHERE,
        chat("out", "Where?", "From day 5, Mira lives in Dune."),
    );
    w.memory = here;
    visit(&w, Step::OutOfScope, &proposals);

    let used = use_record(&w);
    write_use(&mut w, &used, false);
    visit(&w, Step::Use, &proposals);
    write_use(&mut w, &used, true);
    visit(&w, Step::Duplicate, &proposals);
    let new_use = use_record(&w);
    assert_ne!(used, new_use);
    write_use(&mut w, &new_use, false);
    visit(&w, Step::NewUse, &proposals);

    move_to_actions(&mut w, &brin);
    visit(&w, Step::Place, &proposals);
    let new_brin = record(&mut w, "newbrin", OTHER_BRIN);
    move_to_actions(&mut w, &new_brin);
    visit(&w, Step::ExtraSupport, &proposals);
    w.act(&brin, ActKind::Withdraw).unwrap();
    visit(&w, Step::ReplaceSupport, &proposals);

    w.act(&other, ActKind::Withdraw).unwrap();
    visit(&w, Step::PairWithdraw, &proposals);
    w.act(&other, ActKind::Restore).unwrap();
    visit(&w, Step::PairRestore, &proposals);

    let dissent = record(&mut w, "dissent", DISSENT);
    w.act(&dissent, ActKind::Withdraw).unwrap();
    visit(&w, Step::DissentHidden, &proposals);
    w.act(&dissent, ActKind::Restore).unwrap();
    visit(&w, Step::Dissent, &proposals);
    record(&mut w, "correction", CORRECTION);
    visit(&w, Step::Correct, &proposals);

    w.events(vec![HookEvent::TurnFlagged(Flag {
        session: session("lio"),
        record: lio,
    })]);
    visit(&w, Step::Taint, &proposals);
    w.erase(&gone);
    assert!(!w.vault().verified(&gone).unwrap());
    visit(&w, Step::Erase, &proposals);

    let young = w.reply(OLD);
    assert_eq!(w.state.record(&young).unwrap().state, RecallState::In);
    w.wait(40);
    record(&mut w, "after", "Nico visits Beach.");
    assert_ne!(w.state.record(&young).unwrap().state, RecallState::In);
    visit(&w, Step::Age, &proposals);

    let replay = State::as_of(
        w.vault().facts(),
        w.state.head(),
        pneuma_decide::shipped().unwrap(),
    )
    .unwrap();
    assert!(replay == w.state);
    let mut ix = pneuma_recall::ExactIndex::new(w.vault().term_key());
    for item in w.vault().facts().upto(w.state.head()) {
        ix.apply(item, &Texts(w.vault())).unwrap();
    }
    w.state = replay;
    w.ix = ix;
    visit(&w, Step::Replay, &proposals);
}

fn probes(w: &World) -> [Vec<Probe>; 2] {
    let selective = [
        "Mira lives in",
        "Brin works at",
        "Name4 visits",
        "Neri leaves",
        "Tavi born in",
        "Lio visits",
        "Mira lives in or Brin works at or Mira anything",
        "Name15 works at",
        "Any works at",
        "Missing visits",
    ]
    .map(|words| place_words(w, words))
    .into();
    let place = |mode| Path::of_place(pneuma_place::DefaultPlace::of_mode(mode).place);
    let text = place(pneuma_lattice::Mode::Text);
    let actions = place(pneuma_lattice::Mode::Actions);
    let rare = Query {
        place: Some(At::Under(actions)),
        ..Query::default()
    };
    let works = Query {
        predicate: Some(exact(Predicate::of("works-at").unwrap())),
        ..rare.clone()
    };
    let more = vec![
        Probe::One(rare.clone()),
        Probe::One(works.clone()),
        Probe::Union(vec![rare.clone(), works.clone(), rare]),
        Probe::One(Query {
            place: Some(At::Under(text)),
            ..Query::default()
        }),
        Probe::One(Query {
            day: Some(exact(1)),
            ..Query::default()
        }),
        Probe::One(Query {
            place: Some(At::Exactly(actions)),
            ..works
        }),
        Probe::One(Query {
            place: Some(At::Under(Path::new(26, 0, 0).unwrap())),
            ..Query::default()
        }),
        Probe::Union(vec![
            Query {
                place: Some(At::Exactly(actions)),
                ..Query::default()
            },
            Query {
                day: Some(4..=8),
                ..Query::default()
            },
        ]),
        Probe::One(Query {
            day: Some(exact(DAY + 1)),
            ..Query::default()
        }),
        Probe::Union(vec![]),
    ];
    [selective, more]
}

fn checked_answer<'a>(rows: &'a Rows<'_>, ids: &[usize], gate: &Gate<'_>) -> Vec<&'a Row> {
    let mut checked = BTreeSet::new();
    ids.iter()
        .map(|&id| {
            let row = &rows.all()[id];
            assert!(!row.claim.fact.rests_on.is_empty());
            for source in &row.claim.fact.rests_on {
                if checked.insert(&source.record) {
                    assert!(gate.verified(&source.record).unwrap());
                }
            }
            row
        })
        .collect()
}

fn assert_dissent(w: &World, gate: &Gate<'_>) {
    let v = w.vault();
    let ids: Vec<_> = v
        .facts()
        .upto(w.state.head())
        .iter()
        .filter(|item| {
            item.record.kind == Kind::Turn
                && item.record.data.get("path").and_then(|p| p.as_text()) == Some("hook-stop")
        })
        .map(|item| item.id.clone())
        .collect();
    let from = Sources {
        standing: &w.state,
        texts: &Texts(v),
        verify: gate,
    };
    let known = Known::read(&ids, &DATED, &from).unwrap();
    let resolution = valid_time::resolve(
        &known,
        Question {
            day: DAY,
            known: w.state.head(),
        },
        &valid_time::candidate().unwrap(),
    )
    .unwrap();
    let topic = resolution.topic("Mira", "lives-in").unwrap();
    assert_eq!(
        topic.outcome,
        Outcome::Undecided(vec!["Bay".into(), "Cove".into()])
    );
    let records: BTreeSet<_> = topic
        .claims
        .iter()
        .flat_map(|j| j.claim.fact.rests_on.iter().map(|c| c.record.clone()))
        .collect();
    assert_eq!(records, BTreeSet::from([w.reply(OLD), w.reply(DISSENT)]));
}

fn step_assertions(w: &World, step: Step, rows: &Rows<'_>, gate: &Gate<'_>, changes: Changes) {
    let for_subject = |who: &'static str| {
        rows.all()
            .iter()
            .filter(move |r| r.claim.fact.subject == who)
    };
    let mira = || {
        for_subject("Mira")
            .map(|r| r.claim.fact.value.as_str())
            .collect::<Vec<_>>()
    };
    match step {
        Step::Start => assert_eq!(mira(), ["Cove"]),
        Step::Append => {
            assert_eq!(changes.inserted, 1);
            assert_eq!(for_subject("Neri").count(), 1);
        }
        Step::OutOfScope | Step::Use | Step::Duplicate | Step::NewUse => {
            assert_eq!(changes, Changes::default(), "{step:?}");
            assert_eq!(mira(), ["Cove"]);
        }
        Step::Place => {
            assert_eq!(
                changes,
                Changes {
                    moved: 1,
                    posting_edits: 2,
                    ..Changes::default()
                }
            );
            assert_eq!(
                for_subject("Brin").next().unwrap().places[0].slots()[0],
                pneuma_lattice::Mode::Actions.block()
            );
        }
        Step::ExtraSupport => assert_eq!(for_subject("Brin").count(), 2),
        Step::ReplaceSupport => {
            assert_eq!(changes.removed, 1);
            let brin: Vec<_> = for_subject("Brin").collect();
            assert_eq!(brin.len(), 1);
            assert_eq!(brin[0].claim.fact.value, "Dock");
            assert_eq!(brin[0].claim.fact.rests_on[0].record, w.reply(OTHER_BRIN));
        }
        Step::PairWithdraw => {
            assert_eq!(changes.removed, 2);
            assert_eq!(for_subject("Ora").count(), 1);
            assert!(for_subject("Ora").all(|r| r.claim.fact.rests_on.len() == 1));
        }
        Step::PairRestore => {
            assert_eq!(changes.inserted, 2);
            assert!(
                for_subject("Ora").any(|r| r.claim.fact.rests_on.len() == 2 && r.places.len() == 2)
            );
        }
        Step::DissentHidden => assert_eq!(mira(), ["Cove"]),
        Step::Dissent => {
            assert!(mira().is_empty());
            assert_dissent(w, gate);
        }
        Step::Correct => assert_eq!(mira(), ["Elm"]),
        Step::Taint => {
            assert_eq!(changes.removed, 1);
            assert!(for_subject("Lio").next().is_none());
        }
        Step::Erase => {
            assert_eq!(changes.removed, 1);
            assert!(for_subject("Tavi").next().is_none());
        }
        Step::Age | Step::Replay => {
            assert!(mira().is_empty());
            assert_eq!(for_subject("Nico").count(), 1);
        }
    }
}

#[test]
fn incremental_cuts_match_fresh_ordered_evidence_and_replay() {
    let mut index = Index::default();
    let mut before_replay = Vec::new();
    scenario(1, false, |w, step, proposals| {
        if step == Step::Replay {
            index = Index::default();
        }
        let gate = Gate::new(w);
        let snapshot = read(w, &gate, proposals);
        let rows = snapshot.on(DAY).unwrap();
        let (bound, changes, _) = index.refresh(&rows);
        assert_eq!(bound.index.entries.len(), rows.all().len());
        step_assertions(w, step, &rows, &gate, changes);
        let arms = [
            Layout::Incremental(bound),
            Layout::TwoKeys(TwoKeys::new(&rows)),
            Layout::Existing(Reader::new(2, &rows)),
        ];
        let tests = probes(w).into_iter().flatten().chain([
            Probe::One(Query::default()),
            Probe::Union(vec![
                Query::default(),
                Query {
                    day: Some(0..=DAY),
                    ..Query::default()
                },
            ]),
        ]);
        let scan = Reader::Scan(&rows);
        for probe in tests {
            let expected = scan.run(&probe);
            let evidence = checked_answer(&rows, &expected, &gate);
            for arm in &arms {
                let ids = arm.run(&probe);
                assert_eq!(ids, expected, "{step:?}");
                assert_eq!(checked_answer(&rows, &ids, &gate), evidence, "{step:?}");
            }
        }
        // Replay the current cut after erasure, using only surviving sources.
        if step == Step::Age {
            before_replay = rows
                .all()
                .iter()
                .map(|r| (r.claim.clone(), r.places.clone()))
                .collect();
        }
        if step == Step::Replay {
            assert!(rows
                .all()
                .iter()
                .map(|r| (&r.claim, &r.places))
                .eq(before_replay.iter().map(|(c, p)| (c, p))));
        }
    });
}

const MIXES: [&str; 2] = ["selective", "place"];
const LAYOUTS: [&str; 4] = ["scan", "incremental", "two_keys", "full_axes"];
const GROUPS: [u128; 10] = [380, 73, 65, 59, 17, 18, 17, 13, 3, 1];
const GROUP_TOTAL: u128 = 646;
const READ_TOTAL: u128 = 1410;
const ROUNDS: usize = 8;
const STAGES: [&str; 7] = [
    "fresh",
    "discover",
    "maintain_or_build",
    "lookup",
    "recheck",
    "layout_total",
    "checked_total",
];

fn weighted(times: [u128; 10]) -> u128 {
    let mut prefix = 0;
    times
        .into_iter()
        .zip(GROUPS)
        .map(|(cost, weight)| {
            prefix += cost;
            prefix * weight
        })
        .sum()
}

fn measure_panel(name: &str, repeated: bool) {
    let mut measurements: [[[Vec<u128>; STAGES.len()]; LAYOUTS.len()]; MIXES.len()] =
        Default::default();
    let mut peaks = [0; LAYOUTS.len()];
    for round in 0..ROUNDS {
        let mut cut_count = 0;
        let mut cuts = 0;
        let mut totals = [[[0; STAGES.len()]; LAYOUTS.len()]; MIXES.len()];
        let mut index = Index::default();
        scenario(4, repeated, |w, step, proposals| {
            // One refresh charge per distinct head. A verified duplicate
            // belongs to the unchanged group. Replay starts a cold index.
            let began = Instant::now();
            let gate = Gate::new(w);
            let snapshot = read(w, &gate, proposals);
            let rows = snapshot.on(DAY).unwrap();
            let fresh = began.elapsed().as_nanos();
            let fresh_checks = gate.checks.get();
            let requests = probes(w);
            let start = round * 7 + cuts;
            let scan = Reader::Scan(&rows);
            let wanted = requests.each_ref().map(|mix| {
                std::array::from_fn::<_, 10, _>(|i| scan.run(&mix[(start + i) % mix.len()]))
            });
            let rechecks: [[u128; 10]; 2] = std::array::from_fn(|mix| {
                std::array::from_fn(|i| {
                    let now = Instant::now();
                    black_box(checked_answer(&rows, &wanted[mix][i], &gate));
                    now.elapsed().as_nanos()
                })
            });
            let recheck_count = gate.checks.get() - fresh_checks;

            cut_count += 1;
            if step != Step::Duplicate {
                cuts += 1;
            }
            for position in 0..LAYOUTS.len() {
                let arm = (round + cut_count + position) % LAYOUTS.len();
                let (reader, discover, maintain) = match arm {
                    0 => (Layout::Existing(Reader::Scan(&rows)), 0, 0),
                    1 => {
                        let now = Instant::now();
                        let reset = if step == Step::Replay {
                            index = Index::default();
                            now.elapsed().as_nanos()
                        } else {
                            0
                        };
                        let (bound, changes, [discover, maintain]) = index.refresh(&rows);
                        if step == Step::Duplicate {
                            assert_eq!(changes, Changes::default());
                        }
                        if round == 0 {
                            eprintln!(
                                "cut,{name},{step:?},{},{},{},{},{},{},{},{},{}",
                                w.state.head().0,
                                rows.all().len(),
                                changes.inserted,
                                changes.removed,
                                changes.moved,
                                changes.posting_edits,
                                fresh_checks,
                                recheck_count,
                                if matches!(step, Step::Start | Step::Replay) {
                                    "cold"
                                } else {
                                    "refresh"
                                }
                            );
                        }
                        (Layout::Incremental(bound), discover, maintain + reset)
                    }
                    2 | 3 => {
                        let now = Instant::now();
                        let reader = if arm == 2 {
                            Layout::TwoKeys(TwoKeys::new(&rows))
                        } else {
                            Layout::Existing(Reader::new(2, &rows))
                        };
                        (reader, 0, now.elapsed().as_nanos())
                    }
                    _ => unreachable!(),
                };
                if step == Step::Duplicate {
                    if round == 0 && arm == 1 {
                        eprintln!("duplicate,{name},{fresh},{discover},{maintain},{fresh_checks}");
                    }
                    for (mix, query_set) in requests.iter().enumerate() {
                        for (i, expected) in wanted[mix].iter().enumerate() {
                            assert_eq!(
                                &reader.run(&query_set[(start + i) % query_set.len()]),
                                expected
                            );
                        }
                    }
                    continue;
                }
                peaks[arm] = peaks[arm].max(reader.payload_bytes());
                for (mix, query_set) in requests.iter().enumerate() {
                    let durations = std::array::from_fn(|i| {
                        let now = Instant::now();
                        let ids = black_box(
                            reader.run(black_box(&query_set[(start + i) % query_set.len()])),
                        );
                        let elapsed = now.elapsed().as_nanos();
                        assert_eq!(ids, wanted[mix][i], "{step:?} {}", LAYOUTS[arm]);
                        elapsed
                    });
                    let hot = weighted(durations);
                    let verify = weighted(rechecks[mix]);
                    let build = (discover + maintain) * GROUP_TOTAL;
                    let total = build + hot + fresh * GROUP_TOTAL + verify;
                    let stages = [
                        fresh * GROUP_TOTAL,
                        discover * GROUP_TOTAL,
                        maintain * GROUP_TOTAL,
                        hot,
                        verify,
                        build + hot,
                        total,
                    ];
                    for (sum, ns) in totals[mix][arm].iter_mut().zip(stages) {
                        *sum += ns;
                    }
                }
            }
        });
        if round == 0 {
            eprintln!("cuts,{name},{cut_count},{cuts}");
        }
        for (total, timed) in totals.into_iter().zip(measurements.iter_mut()) {
            for (sums, stages) in total.into_iter().zip(timed) {
                for (sum, samples) in sums.into_iter().zip(stages) {
                    samples.push(sum / (cuts as u128 * READ_TOTAL));
                }
            }
        }
    }
    for (mix, costs) in MIXES.into_iter().zip(measurements) {
        for (arm, stages) in costs.into_iter().enumerate() {
            for (stage, samples) in STAGES.into_iter().zip(stages) {
                let (p50, p95) = percentiles(samples);
                eprintln!(
                    "cost,{name},{mix},{},{stage},{p50},{p95},{}",
                    LAYOUTS[arm], peaks[arm]
                );
            }
        }
    }
}

#[test]
#[ignore = "opt-in release timing of verified snapshots, deltas and ordered lookups"]
fn measure_incremental_cuts() {
    if cfg!(debug_assertions) {
        panic!("run with --release");
    }
    assert_eq!(GROUPS.iter().sum::<u128>(), GROUP_TOTAL);
    assert_eq!(
        GROUPS
            .iter()
            .enumerate()
            .map(|(i, n)| (i as u128 + 1) * n)
            .sum::<u128>(),
        READ_TOTAL
    );
    eprintln!("cut,panel,event,head,rows,inserted,removed,moved,posting_edits,fresh_checks,rechecks_for_twenty_probes,mode");
    eprintln!("cost,panel,mix,reader,stage,p50_ns_per_read,p95_ns_per_read,peak_logical_bytes");
    measure_panel("diverse", false);
    measure_panel("repeated", true);
}

#[path = "reuse.rs"]
mod reuse;
