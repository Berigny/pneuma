//! E64-T01. Ordered parity and an opt-in release comparison of lookups.
#![allow(clippy::unwrap_used)]

mod harness;

use std::collections::BTreeSet;
use std::hint::black_box;
use std::time::Instant;

use harness::{chat, Texts, World, PERSON};
use pneuma_lasting_facts::axes::{
    At, Axes, Columns, Path, Predicate, Query, Rows, Snapshot, Subject,
};
use pneuma_lasting_facts::derived::{check, derive, Fact, Proposer, Sources, PREDICATES};
use pneuma_profile::{Actor, Content, Data, FactLog, Kind, Record, RecordId, Seq, SubjectType};
use pneuma_state::State;
use pneuma_store::Clock;

fn union(regions: &[Query], mut find: impl FnMut(&Query) -> Vec<usize>) -> Vec<usize> {
    regions
        .iter()
        .flat_map(&mut find)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// A single compact order. A single subject also allows a binary search
/// on the predicate. Without a subject bound, scan the common table.
struct BySubject<'a> {
    rows: &'a Rows<'a>,
    entries: Vec<(Subject, Predicate, usize)>,
}

impl<'a> BySubject<'a> {
    fn new(rows: &'a Rows<'a>) -> Self {
        let mut entries: Vec<_> = rows
            .all()
            .iter()
            .enumerate()
            .map(|(id, row)| (row.subject, row.predicate, id))
            .collect();
        entries.sort_unstable();
        Self { rows, entries }
    }

    fn payload_bytes(&self) -> usize {
        self.entries.len() * (32 + 4 + 8)
    }

    fn find(&self, q: &Query) -> Vec<usize> {
        let Some(subjects) = &q.subject else {
            return self.rows.filter(q);
        };
        if subjects.is_empty() || q.predicate.as_ref().is_some_and(|p| p.is_empty()) {
            return Vec::new();
        }

        let predicates = q
            .predicate
            .as_ref()
            .filter(|_| subjects.start() == subjects.end());
        let first = self.entries.partition_point(|&(subject, predicate, _)| {
            subject < *subjects.start()
                || (subject == *subjects.start()
                    && predicates.is_some_and(|p| predicate < *p.start()))
        });
        let end = self.entries.partition_point(|&(subject, predicate, _)| {
            subject < *subjects.end()
                || (subject == *subjects.end() && predicates.is_none_or(|p| predicate <= *p.end()))
        });
        if end - first == self.entries.len() {
            return self.rows.filter(q);
        }

        let place = q.place.map(|at| match at {
            At::Exactly(path) => path.number()..=path.number(),
            At::Under(path) => path.range(),
        });
        let mut found: Vec<_> = self.entries[first..end]
            .iter()
            .filter_map(|&(_, predicate, id)| {
                let row = &self.rows.all()[id];
                (q.predicate.as_ref().is_none_or(|p| p.contains(&predicate))
                    && q.day
                        .as_ref()
                        .is_none_or(|d| row.claim.from.is_some_and(|day| d.contains(&day)))
                    && place
                        .as_ref()
                        .is_none_or(|p| row.places.iter().any(|path| p.contains(&path.number()))))
                .then_some(id)
            })
            .collect();
        found.sort_unstable();
        found
    }
}

enum Probe {
    One(Query),
    Union(Vec<Query>),
}

enum Reader<'a> {
    Scan(&'a Rows<'a>),
    Original(Axes<'a>),
    Smallest(Axes<'a>),
    Columns(Columns<'a>),
    Subject(BySubject<'a>),
}

const ARMS: [&str; 5] = ["scan", "axes", "smallest", "columns", "subject"];

impl<'a> Reader<'a> {
    fn new(arm: usize, rows: &'a Rows<'a>) -> Self {
        match arm {
            0 => Self::Scan(rows),
            1 => Self::Original(Axes::new(rows)),
            2 => Self::Smallest(Axes::new(rows)),
            3 => Self::Columns(Columns::new(rows)),
            4 => Self::Subject(BySubject::new(rows)),
            _ => unreachable!("one arm per reader"),
        }
    }

    fn payload_bytes(&self) -> usize {
        match self {
            Self::Scan(_) => 0,
            Self::Original(axes) | Self::Smallest(axes) => axes.payload_bytes(),
            Self::Columns(columns) => columns.payload_bytes(),
            Self::Subject(subject) => subject.payload_bytes(),
        }
    }

    fn run(&self, probe: &Probe) -> Vec<usize> {
        match (self, probe) {
            (Self::Original(axes), Probe::Union(regions)) => axes.find_any(regions),
            (Self::Smallest(axes), Probe::Union(regions)) => axes.find_any_smallest(regions),
            (_, Probe::Union(regions)) => union(regions, |q| self.one(q)),
            (_, Probe::One(q)) => self.one(q),
        }
    }

    fn one(&self, q: &Query) -> Vec<usize> {
        match self {
            Self::Scan(rows) => rows.filter(q),
            Self::Original(axes) => axes.find(q),
            Self::Smallest(axes) => axes.find_smallest(q),
            Self::Columns(columns) => columns.find(q),
            Self::Subject(subject) => subject.find(q),
        }
    }
}

fn parity(rows: &Rows<'_>, probes: &[Probe]) {
    let readers: [_; ARMS.len()] = std::array::from_fn(|arm| Reader::new(arm, rows));
    for (i, probe) in probes.iter().enumerate() {
        let expected = readers[0].run(probe);
        for (name, reader) in ARMS.iter().zip(&readers).skip(1) {
            assert_eq!(reader.run(probe), expected, "{name} on probe {i}");
        }
    }
    assert_eq!(readers[1].payload_bytes(), readers[2].payload_bytes());
}

fn record(w: &mut World, session: &str, reply: &str) -> RecordId {
    w.events(chat(session, "Please give the facts.", reply));
    w.reply(reply)
}

fn sources<'a>(w: &'a World, texts: &'a Texts<'_>) -> Sources<'a> {
    Sources {
        standing: &w.state,
        texts,
        verify: w.vault(),
    }
}

fn derive_in(w: &World, id: &RecordId) -> Vec<pneuma_lasting_facts::derived::Accepted> {
    derive(id, &PREDICATES, &sources(w, &Texts(w.vault()))).unwrap()
}

/// Give the second genuine source for the joint fact a different primary
/// place using an ordinary logged claim for an open mode.
fn joint_fact(w: &mut World) -> Fact {
    let first = record(w, "first", "Ora works at Quay.");
    let second = record(w, "second", "Ora works at Quay. Thanks for asking.");
    let other = pneuma_place::DefaultPlace::of_mode(pneuma_lattice::Mode::Actions).place;
    let claim = Record {
        kind: Kind::PlaceClaim,
        subject: pneuma_profile::Subject {
            kind: SubjectType::Record,
            key: second.to_string(),
        },
        actor: Actor::Human { id: PERSON.into() },
        at: pneuma_profile::deterministic_at(w.clock.now(), &[]),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("address", Data::List(vec![Data::text(other.to_string())])),
            ("also", Data::set(std::iter::empty())),
        ])),
        data: Data::Map(Default::default()),
    };
    w.vault.as_mut().unwrap().append_events(&[claim]).unwrap();
    w.catch_up();
    assert_eq!(
        w.state
            .record(&second)
            .unwrap()
            .place
            .as_ref()
            .unwrap()
            .place,
        other.to_string()
    );
    let mut fact = derive_in(w, &first).remove(0).fact;
    fact.rests_on
        .extend(derive_in(w, &second).remove(0).fact.rests_on);
    fact
}

fn scripted(w: &mut World, groups: usize, dated: bool) -> Vec<RecordId> {
    (0..groups)
        .map(|group| {
            let reply = (0..24)
                .map(|i| {
                    let topic = 24 * group + i;
                    let sentence = match topic % 16 {
                        14 => format!("Name{topic} lives in Dell."),
                        15 => format!("Name{topic} works at Pine."),
                        _ => format!("Name{topic} visits Cove."),
                    };
                    if dated && topic % 3 != 0 {
                        format!("From day {}, {sentence}", topic % 9)
                    } else {
                        sentence
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
            record(w, &format!("group{group}"), &reply)
        })
        .collect()
}

fn with_reference(use_rows: impl FnOnce(&Rows<'_>, &World)) {
    let mut w = World::new();
    scripted(&mut w, 4, true);
    let fact = joint_fact(&mut w);
    let v = w.vault();
    let snapshot = Snapshot::read(
        v.facts(),
        &w.state,
        &Texts(v),
        v,
        v.term_key(),
        &[(fact, Proposer::Code)],
    )
    .unwrap();
    let rows = snapshot.on(10).unwrap();
    assert_eq!(rows.all().len(), 99);
    assert_eq!(
        rows.all().iter().filter(|r| r.claim.from.is_some()).count(),
        64
    );
    assert_eq!(rows.all().iter().filter(|r| r.places.len() == 2).count(), 1);
    use_rows(&rows, &w);
}

fn exact<T: Copy>(value: T) -> std::ops::RangeInclusive<T> {
    value..=value
}

#[test]
fn checked_rows_match_on_every_axis_and_overlapping_regions() {
    with_reference(|rows, w| {
        let mut probes = vec![Probe::Union(vec![]), Probe::One(Query::default())];
        for row in rows.all() {
            for mask in 0..16 {
                probes.push(Probe::One(Query {
                    place: (mask & 1 != 0).then_some(At::Under(row.places[0])),
                    subject: (mask & 2 != 0).then_some(exact(row.subject)),
                    predicate: (mask & 4 != 0).then_some(exact(row.predicate)),
                    day: (mask & 8 != 0).then_some(exact(row.claim.from.unwrap_or(0))),
                }));
            }
        }
        let joint = rows.all().iter().position(|r| r.places.len() == 2).unwrap();
        let row = &rows.all()[joint];
        let broad = Query {
            place: Some(At::Under(row.places[0])),
            subject: Some(exact(row.subject)),
            ..Query::default()
        };
        let narrow = Query {
            place: Some(At::Exactly(row.places[1])),
            ..broad.clone()
        };
        let scan = union(&[broad.clone(), narrow.clone(), broad.clone()], |q| {
            rows.filter(q)
        });
        assert!(scan.contains(&joint));
        assert!(scan.len() > rows.filter(&narrow).len());
        probes.push(Probe::Union(vec![broad.clone(), narrow.clone(), broad]));
        probes.push(Probe::Union(vec![narrow, Query::default()]));

        let missing = Subject::of(w.vault().term_key(), "Nobody");
        let reversed = row.subject.max(missing)..=row.subject.min(missing);
        probes.extend([
            Probe::One(Query {
                subject: Some(exact(missing)),
                ..Query::default()
            }),
            Probe::One(Query {
                subject: Some(reversed),
                ..Query::default()
            }),
            Probe::One(Query {
                day: Some((u64::MAX - 1)..=u64::MAX),
                ..Query::default()
            }),
        ]);
        let mut subjects: Vec<_> = rows.all().iter().map(|row| row.subject).collect();
        subjects.sort_unstable();
        probes.push(Probe::One(Query {
            subject: Some(subjects[5]..=subjects[25]),
            predicate: Some(
                Predicate::of("lives-in").unwrap()..=Predicate::of("works-at").unwrap(),
            ),
            day: Some(1..=5),
            ..Query::default()
        }));
        for (_, mix) in mixes(rows, w) {
            probes.extend(mix);
        }
        parity(rows, &probes);
    });
}

#[test]
fn missing_place_and_day_do_not_match_bounds() {
    let reply = "Ora works at Quay.";
    let w = World::of(chat("early", "Where?", reply));
    let v = w.vault();
    let id = w.reply(reply);
    let log = v.facts();
    let placed = log
        .upto(w.state.head())
        .iter()
        .find(|item| item.record.kind == Kind::PlaceClaim && item.record.subject.key == id.as_str())
        .unwrap()
        .seq;
    let state = State::as_of(log, Seq(placed.0 - 1), pneuma_decide::shipped().unwrap()).unwrap();
    let from = Sources {
        standing: &state,
        texts: &Texts(v),
        verify: v,
    };
    let facts = derive(&id, &PREDICATES, &from).unwrap();
    let rows = Rows::from_checked(&state, v.term_key(), &PREDICATES, &facts).unwrap();
    let place =
        Path::of_place(pneuma_place::DefaultPlace::of_mode(pneuma_lattice::Mode::Text).place);
    let dated = Query {
        day: Some(0..=10),
        ..Query::default()
    };
    let placed = Query {
        place: Some(At::Under(place)),
        ..Query::default()
    };
    assert_eq!(rows.filter(&Query::default()), [0]);
    assert!(rows.filter(&dated).is_empty());
    assert!(rows.filter(&placed).is_empty());
    let probes = [
        Probe::One(dated),
        Probe::One(placed),
        Probe::One(Query::default()),
    ];
    parity(&rows, &probes);
    parity(
        &Rows::from_checked(&state, v.term_key(), &PREDICATES, &[]).unwrap(),
        &probes,
    );
}

fn mixes(rows: &Rows<'_>, w: &World) -> [(&'static str, Vec<Probe>); 2] {
    let hot = Predicate::of("visits").unwrap();
    let rare = Predicate::of("works-at").unwrap();
    let absent = Subject::of(w.vault().term_key(), "Nobody");
    let by_hot = Query {
        predicate: Some(exact(hot)),
        ..Query::default()
    };
    let all_predicates = Query {
        predicate: Some(Predicate::of("allergic-to").unwrap()..=rare),
        ..Query::default()
    };
    let joint = rows.all().iter().find(|row| row.places.len() == 2).unwrap();
    let dominant = joint.places[0];
    let joint_topic = Query {
        subject: Some(exact(joint.subject)),
        predicate: Some(exact(joint.predicate)),
        ..Query::default()
    };
    let has_days = rows.all().iter().any(|row| row.claim.from.is_some());
    let mut seen = BTreeSet::new();
    let eligible = rows
        .all()
        .iter()
        .filter(|r| r.claim.fact.subject != "Name0");
    let topics: Vec<_> = eligible
        .filter(|r| r.predicate == hot)
        .map(|r| r.subject)
        .filter(|&subject| seen.insert(subject))
        .take(20)
        .collect();
    let narrow: Vec<_> = (0..20)
        .map(|i| {
            let subject = exact(topics[i % topics.len()]);
            let topic = Query {
                subject: Some(subject.clone()),
                ..by_hot.clone()
            };
            match i % 10 {
                0..=5 => Probe::One(topic),
                6 => Probe::One(Query {
                    subject: Some(subject),
                    ..Query::default()
                }),
                7 => Probe::One(Query {
                    predicate: Some(exact(rare)),
                    ..Query::default()
                }),
                8 => Probe::One(Query {
                    subject: Some(exact(absent)),
                    ..by_hot.clone()
                }),
                _ => Probe::Union(vec![
                    topic,
                    Query {
                        place: Some(At::Under(dominant)),
                        ..joint_topic.clone()
                    },
                    Query {
                        place: Some(At::Exactly(joint.places[1])),
                        ..joint_topic.clone()
                    },
                ]),
            }
        })
        .collect();
    let broad = (0..20)
        .map(|i| match i {
            0..=9 => Probe::One(by_hot.clone()),
            10..=13 => Probe::One(all_predicates.clone()),
            16 if has_days => Probe::One(Query {
                day: Some(0..=8),
                ..Query::default()
            }),
            14..=16 => Probe::One(Query {
                place: Some(At::Under(dominant)),
                ..Query::default()
            }),
            17..=18 => Probe::One(Query::default()),
            _ => Probe::Union(vec![by_hot.clone(), all_predicates.clone()]),
        })
        .collect();
    [("selective", narrow), ("broad", broad)]
}

const ROUNDS: usize = 20;

fn percentiles(mut samples: Vec<u128>) -> (u128, u128) {
    samples.sort_unstable();
    let rank = |p: usize| (p * samples.len()).div_ceil(100) - 1;
    (samples[rank(50)], samples[rank(95)])
}

fn time_panel(panel: &str, rows: &Rows<'_>, w: &World) {
    for (mix, probes) in mixes(rows, w) {
        parity(rows, &probes);
        let hits = probes
            .iter()
            .map(|probe| Reader::Scan(rows).run(probe).len())
            .collect::<Vec<_>>();
        eprintln!(
            "mix,{panel},{},{mix},{},{},{}",
            rows.all().len(),
            hits.iter().min().unwrap(),
            hits.iter().sum::<usize>() / hits.len(),
            hits.iter().max().unwrap()
        );

        for count in [1, 10, 100, 1000] {
            let mut build: [Vec<_>; ARMS.len()] = Default::default();
            let mut lookup: [Vec<_>; ARMS.len()] = Default::default();
            let mut amortized: [Vec<_>; ARMS.len()] = Default::default();
            let mut payload = [0; ARMS.len()];
            for round in 0..ROUNDS {
                for position in 0..ARMS.len() {
                    let arm = (round + position) % ARMS.len();
                    let before = Instant::now();
                    let reader = black_box(Reader::new(black_box(arm), black_box(rows)));
                    let building = if arm == 0 {
                        0
                    } else {
                        before.elapsed().as_nanos()
                    };
                    payload[arm] = reader.payload_bytes();

                    let start = round * 7;
                    let before = Instant::now();
                    for i in start..start + count {
                        black_box(reader.run(black_box(&probes[i % probes.len()])));
                    }
                    let reading = before.elapsed().as_nanos();
                    build[arm].push(building);
                    lookup[arm].push(reading / count as u128);
                    amortized[arm].push((building + reading) / count as u128);
                }
            }
            for (arm, name) in ARMS.into_iter().enumerate() {
                let (b50, b95) = percentiles(std::mem::take(&mut build[arm]));
                let (q50, q95) = percentiles(std::mem::take(&mut lookup[arm]));
                let (c50, c95) = percentiles(std::mem::take(&mut amortized[arm]));
                eprintln!(
                    "cost,{panel},{},{mix},{count},{name},{},{b50},{b95},{q50},{q95},{c50},{c95}",
                    rows.all().len(),
                    payload[arm]
                );
            }
        }
    }
}

#[test]
#[ignore = "opt-in release timing, including the synthetic scaling fixture"]
fn measure_lookup_crossover() {
    if cfg!(debug_assertions) {
        panic!("run with --release");
    }
    eprintln!("cost,panel,rows,mix,reads,arm,logical_bytes,build_p50_ns,build_p95_ns,lookup_per_read_p50_ns,lookup_per_read_p95_ns,amortized_per_read_p50_ns,amortized_per_read_p95_ns");
    eprintln!("mix,panel,rows,mix,min_count,mean_count_rounded_down,max_count");
    with_reference(|rows, w| time_panel("checked", rows, w));

    let mut w = World::new();
    let ids = scripted(&mut w, 10, false);
    let pair = joint_fact(&mut w);
    let v = w.vault();
    let texts = Texts(v);
    let from = sources(&w, &texts);
    let catalog: Vec<_> = ids.iter().flat_map(|id| derive_in(&w, id)).collect();
    assert_eq!(catalog.len(), 240);
    let joint = check(&pair, Proposer::Code, &PREDICATES, &from)
        .unwrap()
        .unwrap();
    for count in [100, 1_000, 10_000, 50_000] {
        // Multiplicities are manufactured. These offsets are not distinct
        // facts or independent witnesses, even though the templates passed.
        let facts: Vec<_> = (0..count)
            .map(|i| match (i % 20, i % 4) {
                (0, _) => joint.clone(),
                (_, 0) => catalog[0].clone(),
                _ => catalog[1 + (i * 73 % (catalog.len() - 1))].clone(),
            })
            .collect();
        let rows = Rows::from_checked(&w.state, v.term_key(), &PREDICATES, &facts).unwrap();
        assert_eq!(
            rows.all()
                .iter()
                .filter(|row| row.places.len() == 2)
                .count(),
            count / 20
        );
        time_panel("repeated", &rows, &w);
    }
}

// End-to-end within the checked projection. Include preparation, placement,
// fresh source checks and assembly. This small grammar has no temporal rules.
fn place_words(w: &World, words: &str) -> Probe {
    let single = |part: &str| {
        let (subject, predicate) = part.split_once(' ').unwrap();
        Query {
            subject: (subject != "Any").then(|| exact(Subject::of(w.vault().term_key(), subject))),
            predicate: (predicate != "anything")
                .then(|| exact(Predicate::of(&predicate.replace(' ', "-")).unwrap())),
            ..Query::default()
        }
    };
    if words.contains(" or ") {
        Probe::Union(words.split(" or ").map(single).collect())
    } else {
        Probe::One(single(words))
    }
}

const WORDS: [&str; 10] = [
    "Name4 visits",
    "Name2 anything",
    "Name15 works at",
    "Missing visits",
    "Name1 visits or Name1 anything or Name3 visits",
    "Name12 lives in",
    "Name3 visits",
    "Name14 lives in",
    "Any works at",
    "Any visits",
];

fn checked_run(
    w: &World,
    ids: &[RecordId],
    arm: usize,
    start: usize,
    reads: usize,
) -> (Vec<Vec<String>>, [u128; 4]) {
    let began = Instant::now();
    let texts = Texts(w.vault());
    let from = sources(w, &texts);
    let facts: Vec<_> = ids.iter().flat_map(|id| derive_in(w, id)).collect();
    let rows = Rows::from_checked(&w.state, w.vault().term_key(), &PREDICATES, &facts).unwrap();
    let prepared = began.elapsed().as_nanos();
    let reader = Reader::new(arm, &rows);
    let mut lookup = 0;
    let mut verify = 0;
    let mut answers = Vec::new();
    for i in start..start + reads {
        let now = Instant::now();
        let offsets = reader.run(&place_words(w, black_box(WORDS[i % WORDS.len()])));
        lookup += now.elapsed().as_nanos();
        let now = Instant::now();
        let answer: Vec<String> = offsets
            .into_iter()
            .map(|offset| {
                let fact = &facts[offset];
                let confirmed = check(&fact.fact, fact.by, &PREDICATES, &from)
                    .unwrap()
                    .unwrap();
                assert_eq!(&confirmed, fact);
                let row = &rows.all()[offset];
                format!("{} {}", row.id, confirmed.fact.value)
            })
            .collect();
        answers.push(answer);
        verify += now.elapsed().as_nanos();
    }
    drop(reader);
    drop(rows);
    drop(facts);
    let elapsed = began.elapsed().as_nanos();
    (answers, [prepared, lookup, verify, elapsed])
}

#[test]
fn checked_projections_return_identical_values_and_citations() {
    let mut w = World::new();
    let ids = scripted(&mut w, 1, false);
    let (wanted, _) = checked_run(&w, &ids, 0, 0, WORDS.len());
    assert_eq!(
        wanted.iter().map(Vec::len).collect::<Vec<_>>(),
        [1, 1, 1, 0, 2, 0, 1, 1, 1, 22]
    );
    for arm in 1..ARMS.len() {
        assert_eq!(checked_run(&w, &ids, arm, 0, WORDS.len()).0, wanted);
    }
}

#[test]
#[ignore = "opt-in timing, no wall-clock assertion"]
fn measure_checked_projection() {
    if cfg!(debug_assertions) {
        panic!("run with --release");
    }
    let mut w = World::new();
    let ids = scripted(&mut w, 4, false);
    for reads in [1, 10] {
        let mut timings: [[Vec<u128>; 4]; ARMS.len()] = Default::default();
        for round in 0..ROUNDS {
            let mut reference = None;
            for pos in 0..ARMS.len() {
                let arm = (round + pos) % ARMS.len();
                let (answer, times) = checked_run(&w, &ids, arm, round * 7, reads);
                assert_eq!(reference.get_or_insert_with(|| answer.clone()), &answer);
                for (column, time) in timings[arm].iter_mut().zip(times) {
                    column.push(time / reads as u128);
                }
            }
        }
        for (name, columns) in ARMS.iter().zip(timings) {
            eprintln!(
                "checked {reads} {name} (prepare, select, recheck, total), ns/read p50,p95 {:?}",
                columns.map(percentiles)
            );
        }
    }
}

#[path = "selective_layouts/two_keys.rs"]
mod two_keys;

#[path = "selective_layouts/incremental.rs"]
mod incremental;
