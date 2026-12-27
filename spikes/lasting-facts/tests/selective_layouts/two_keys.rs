//! Focused E64-T01 comparison with an additional predicate order.

use super::{
    black_box, check, derive_in, exact, joint_fact, mixes, percentiles, scripted, sources, union,
    with_reference, At, Axes, BySubject, Instant, Path, Predicate, Probe, Proposer, Query, Reader,
    Rows, Texts, World, PREDICATES,
};
use std::collections::BTreeSet;

struct ByTwoKeys<'a> {
    subject: BySubject<'a>,
    predicates: Vec<(Predicate, usize)>,
}

impl<'a> ByTwoKeys<'a> {
    fn new(rows: &'a Rows<'a>) -> Self {
        let subject = BySubject::new(rows);
        let mut predicates: Vec<_> = rows
            .all()
            .iter()
            .enumerate()
            .map(|(id, row)| (row.predicate, id))
            .collect();
        predicates.sort_unstable();
        Self {
            subject,
            predicates,
        }
    }

    fn payload_bytes(&self) -> usize {
        self.subject.payload_bytes() + self.predicates.len() * (4 + 8)
    }

    fn find(&self, q: &Query) -> Vec<usize> {
        if q.subject.is_some() {
            return self.subject.find(q);
        }
        let rows = self.subject.rows;
        let Some(bounds) = &q.predicate else {
            return rows.filter(q);
        };
        if bounds.is_empty() {
            return Vec::new();
        }
        let first = self.predicates.partition_point(|(p, _)| p < bounds.start());
        let end = self.predicates.partition_point(|(p, _)| p <= bounds.end());
        let place = q.place.map(|at| match at {
            At::Exactly(path) => path.number()..=path.number(),
            At::Under(path) => path.range(),
        });
        let mut found: Vec<_> = self.predicates[first..end]
            .iter()
            .filter_map(|&(_, id)| {
                if place.is_none() && q.day.is_none() {
                    return Some(id);
                }
                let row = &rows.all()[id];
                (place
                    .as_ref()
                    .is_none_or(|p| row.places.iter().any(|path| p.contains(&path.number())))
                    && q.day
                        .as_ref()
                        .is_none_or(|d| row.claim.from.is_some_and(|day| d.contains(&day))))
                .then_some(id)
            })
            .collect();
        // Exact predicates already give ascending, unique row offsets.
        if bounds.start() != bounds.end() {
            found.sort_unstable();
        }
        found
    }

    fn run(&self, probe: &Probe) -> Vec<usize> {
        match probe {
            Probe::One(q) => self.find(q),
            Probe::Union(regions) => union(regions, |q| self.find(q)),
        }
    }
}

const ARMS: [&str; 3] = ["scan", "smallest", "two_keys"];

enum Arm<'a> {
    Existing(Reader<'a>),
    TwoKeys(ByTwoKeys<'a>),
}

impl<'a> Arm<'a> {
    fn new(arm: usize, rows: &'a Rows<'a>) -> Self {
        match arm {
            0 => Self::Existing(Reader::Scan(rows)),
            1 => Self::Existing(Reader::Smallest(Axes::new(rows))),
            2 => Self::TwoKeys(ByTwoKeys::new(rows)),
            _ => unreachable!("one arm per timing layout"),
        }
    }

    fn payload_bytes(&self) -> usize {
        match self {
            Self::Existing(r) => r.payload_bytes(),
            Self::TwoKeys(r) => r.payload_bytes(),
        }
    }

    fn run(&self, probe: &Probe) -> Vec<usize> {
        match self {
            Self::Existing(r) => r.run(probe),
            Self::TwoKeys(r) => r.run(probe),
        }
    }
}

fn parity(rows: &Rows<'_>, probes: &[Probe]) -> Vec<usize> {
    let scan = Reader::Scan(rows);
    let smallest = Reader::Smallest(Axes::new(rows));
    let two_keys = ByTwoKeys::new(rows);
    probes
        .iter()
        .enumerate()
        .map(|(i, probe)| {
            let expected = scan.run(probe);
            assert_eq!(smallest.run(probe), expected, "smallest, probe {i}");
            assert_eq!(two_keys.run(probe), expected, "two keys, probe {i}");
            expected.len()
        })
        .collect()
}

fn stress(rows: &Rows<'_>) -> Vec<Probe> {
    let joint = rows.all().iter().find(|row| row.places.len() == 2).unwrap();
    let dominant = joint.places[0];
    let rare_place = joint.places[1];
    let rare_predicates = [
        Predicate::of("lives-in").unwrap(),
        Predicate::of("works-at").unwrap(),
    ];
    let hot = Predicate::of("visits").unwrap();
    let mut seen = BTreeSet::new();
    let topics: Vec<_> = rows
        .all()
        .iter()
        .filter(|r| r.predicate == hot && r.claim.fact.subject != "Name0")
        .filter(|r| seen.insert(r.subject))
        .take(4)
        .collect();
    assert_eq!(topics.len(), 4);
    let days: Vec<_> = rows
        .all()
        .iter()
        .filter_map(|r| r.claim.from)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .take(4)
        .collect();
    let joint_topic = Query {
        subject: Some(exact(joint.subject)),
        predicate: Some(exact(joint.predicate)),
        ..Query::default()
    };
    let mut probes = Vec::new();
    for (i, row) in topics.into_iter().enumerate() {
        let place = if i % 2 == 0 {
            At::Exactly(rare_place)
        } else {
            At::Under(rare_place)
        };
        let by_place = Query {
            place: Some(place),
            ..Query::default()
        };
        probes.extend([
            Probe::One(by_place.clone()),
            Probe::One(Query {
                predicate: Some(exact(rare_predicates[i % 2])),
                ..Query::default()
            }),
            Probe::One(Query {
                subject: Some(exact(row.subject)),
                ..Query::default()
            }),
            Probe::One(Query {
                place: Some(At::Exactly(row.places[0])),
                subject: Some(exact(row.subject)),
                predicate: Some(exact(row.predicate)),
                ..Query::default()
            }),
            Probe::Union(vec![
                by_place,
                Query {
                    place: Some(At::Under(dominant)),
                    ..joint_topic.clone()
                },
                Query {
                    place: Some(At::Exactly(rare_place)),
                    ..joint_topic.clone()
                },
            ]),
        ]);
        if let Some(&day) = days.get(i) {
            probes.push(Probe::One(Query {
                day: Some(exact(day)),
                ..Query::default()
            }));
        }
    }
    probes
}

fn panels(rows: &Rows<'_>, w: &World) -> [(&'static str, Vec<Probe>); 2] {
    let [selective, _] = mixes(rows, w);
    [selective, ("stress", stress(rows))]
}

// The same catalog and multiplicities as the original timing test.
fn with_repeated(counts: &[usize], mut test: impl FnMut(&Rows<'_>, &World)) {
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
    for &count in counts {
        let facts: Vec<_> = (0..count)
            .map(|i| match (i % 20, i % 4) {
                (0, _) => joint.clone(),
                (_, 0) => catalog[0].clone(),
                _ => catalog[1 + (i * 73 % (catalog.len() - 1))].clone(),
            })
            .collect();
        let rows = Rows::from_checked(&w.state, v.term_key(), &PREDICATES, &facts).unwrap();
        assert_eq!(rows.all().len(), count);
        assert_eq!(
            rows.all().iter().filter(|r| r.places.len() == 2).count(),
            count / 20
        );
        test(&rows, &w);
    }
}

fn checked_counts(rows: &Rows<'_>, mix: &str, probes: &[Probe]) -> Vec<usize> {
    let counts = parity(rows, probes);
    if mix == "stress" {
        let dated = rows.all().iter().any(|r| r.claim.from.is_some());
        assert_eq!(probes.len(), if dated { 24 } else { 20 });
        assert!(counts.iter().all(|&n| n > 0 && n * 5 <= rows.all().len()));
    }
    counts
}

#[test]
fn two_key_order_matches_scan_in_checked_and_repeated_panels() {
    with_reference(|rows, w| {
        for (mix, probes) in panels(rows, w) {
            checked_counts(rows, mix, &probes);
        }
        let low = Predicate::of("lives-in").unwrap();
        let high = Predicate::of("works-at").unwrap();
        let absent = Predicate::of("allergic-to").unwrap();
        let predicate_run = Query {
            predicate: Some(low..=high),
            ..Query::default()
        };
        let dated_place = Query {
            place: Some(At::Under(Path::of_place(
                pneuma_place::DefaultPlace::of_mode(pneuma_lattice::Mode::Text).place,
            ))),
            day: Some(1..=4),
            ..predicate_run.clone()
        };
        let probes = [
            Probe::One(Query::default()),
            Probe::One(Query {
                predicate: Some(high..=low),
                ..Query::default()
            }),
            Probe::One(Query {
                predicate: Some(exact(absent)),
                ..Query::default()
            }),
            Probe::One(predicate_run.clone()),
            Probe::One(dated_place.clone()),
            Probe::Union(vec![]),
            Probe::Union(vec![dated_place, predicate_run, Query::default()]),
        ];
        let counts = parity(rows, &probes);
        assert_eq!(
            (counts[0], counts[1], counts[2], counts[5], counts[6]),
            (rows.all().len(), 0, 0, 0, rows.all().len())
        );
        assert!(counts[3] > counts[4] && counts[4] > 0);
    });
    with_repeated(&[200], |rows, w| {
        for (mix, probes) in panels(rows, w) {
            checked_counts(rows, mix, &probes);
        }
    });
}

const ROUNDS: usize = 24;

#[derive(Default)]
struct Samples {
    build: Vec<u128>,
    lookup: Vec<u128>,
    amortized: Vec<u128>,
    payload: usize,
}

fn time_panel(panel: &str, rows: &Rows<'_>, w: &World) {
    let n = rows.all().len();
    for (mix, probes) in panels(rows, w) {
        let counts = checked_counts(rows, mix, &probes);
        eprintln!(
            "mix,{panel},{n},{mix},{},{},{}",
            counts.iter().min().unwrap(),
            counts.iter().sum::<usize>() / counts.len(),
            counts.iter().max().unwrap()
        );
        for reads in [1, 1000] {
            let mut samples: [Samples; ARMS.len()] = Default::default();
            for round in 0..ROUNDS {
                for position in 0..ARMS.len() {
                    let arm = (round + position) % ARMS.len();
                    let before = Instant::now();
                    let reader = black_box(Arm::new(black_box(arm), black_box(rows)));
                    let build = if arm == 0 {
                        0
                    } else {
                        before.elapsed().as_nanos()
                    };
                    let start = round * 7;
                    let before = Instant::now();
                    for i in start..start + reads {
                        black_box(reader.run(black_box(&probes[i % probes.len()])));
                    }
                    let elapsed = before.elapsed().as_nanos();
                    let s = &mut samples[arm];
                    s.build.push(build);
                    s.lookup.push(elapsed / reads as u128);
                    s.amortized.push((build + elapsed) / reads as u128);
                    s.payload = reader.payload_bytes();
                }
            }
            for (arm, s) in ARMS.into_iter().zip(samples) {
                let (b50, b95) = percentiles(s.build);
                let (q50, q95) = percentiles(s.lookup);
                let (a50, a95) = percentiles(s.amortized);
                eprintln!(
                    "cost,{panel},{n},{mix},{reads},{arm},{},{b50},{b95},{q50},{q95},{a50},{a95}",
                    s.payload
                );
            }
        }
    }
}

#[test]
#[ignore = "opt-in release comparison of the smallest slice and two-key order"]
fn measure_two_key_ablation() {
    if cfg!(debug_assertions) {
        panic!("run with --release");
    }
    eprintln!("cost,panel,rows,mix,reads,arm,logical_bytes,build_p50_ns,build_p95_ns,lookup_per_read_p50_ns,lookup_per_read_p95_ns,amortized_per_read_p50_ns,amortized_per_read_p95_ns");
    eprintln!("mix,panel,rows,mix,min_count,mean_count_rounded_down,max_count");
    with_reference(|rows, w| time_panel("checked", rows, w));
    with_repeated(&[10_000, 50_000], |rows, w| time_panel("repeated", rows, w));
}
