//! Local E59-T06 measurements. Replay the synthetic hook input in time
//! order and use the same witnessed reader as E59-T09. Compare the two
//! brief entry points over identical candidate rows and ordinary hits.

#![allow(clippy::unwrap_used)]

#[path = "../src/harness/stated.rs"]
#[allow(dead_code)]
mod stated;
#[path = "../../lasting-facts/tests/harness/mod.rs"]
mod world;

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::hint::black_box;
use std::time::Instant;

use pneuma_assistant_eval::{generate, Params, Person, Value};
use pneuma_capture::{ActKind, HookEvent, ToolKind, ToolPart, ToolUse};
use pneuma_lasting_facts::axes::{At, Path, Snapshot};
use pneuma_lasting_facts::brief::{
    assemble, assemble_ranges, Asked, Class, Given, ProjectRanges, QuestionRange, RangeFact,
    RangedGiven, Reads, SHARES,
};
use pneuma_lasting_facts::derived::{check, derive, Accepted, Predicates, Sources, PREDICATES};
use pneuma_lasting_facts::place_question::InScope;
use pneuma_match::Form;
use pneuma_profile::{period_of, FactLog, Kind, RecordId, Seq, Timestamp};
use pneuma_recall::{recall, Hit, Query, RecallError, Reply, TextSource, Verifier};
use pneuma_state::State;

use world::{asked, caller, chat, end, session, Texts, World, HERE, PERIOD, T0};

// Adapters for the existing reader, which is private to the eval harness.
type HarnessError = String;

fn bad(part: &str, detail: &str) -> HarnessError {
    format!("{part}: {detail}")
}

fn fail<E: Debug>(part: &'static str) -> impl Fn(E) -> HarnessError {
    move |e| format!("{part}: {e:?}")
}

struct VaultArm {
    state: State,
}

struct Probe {
    text: String,
    kind: String,
}

struct Script {
    probes: Vec<Probe>,
}

impl Script {
    fn read(person: &Person, _: &Params) -> Result<Self, HarnessError> {
        Ok(Self {
            probes: person
                .of("probe")
                .into_iter()
                .map(|p| Probe {
                    text: p.str("text").to_owned(),
                    kind: p.str("kind").to_owned(),
                })
                .collect(),
        })
    }
}

fn by_period<'a>(person: &'a Person, kind: &str) -> BTreeMap<u64, Vec<&'a Value>> {
    let mut series = BTreeMap::<_, Vec<_>>::new();
    for r in person.of(kind) {
        series.entry(r.int("period").unwrap()).or_default().push(r);
    }
    series
}

/// The script's event-to-record table belongs to capture. Its labels
/// become withdrawal or erase acts and are never given to a brief reader.
#[derive(Default)]
struct Acts<'a> {
    by_fact: BTreeMap<&'a str, Vec<RecordId>>,
}

impl<'a> Acts<'a> {
    fn write(
        &mut self,
        world: &mut World,
        records: &BTreeMap<&str, RecordId>,
        events: &[&'a Value],
    ) {
        for event in events {
            let fact = event.str("fact");
            match event.str("kind") {
                "retract" | "erase" => {
                    for id in self.by_fact.remove(fact).unwrap_or_default() {
                        if event.str("kind") == "erase" {
                            world.erase(&id);
                        } else {
                            world.act(&id, ActKind::Withdraw).unwrap();
                        }
                    }
                }
                _ => {
                    if let Some(id) = records.get(event.str("turn")) {
                        self.by_fact.entry(fact).or_default().push(id.clone());
                    }
                }
            }
        }
    }
}

fn capture<'a>(w: &mut World, period: u64, turns: &[&'a Value]) -> BTreeMap<&'a str, RecordId> {
    let start = T0 + PERIOD * i64::try_from(period).unwrap();
    *w.clock.0.lock().unwrap() = Timestamp {
        secs: start,
        nanos: 0,
    };
    let mut hooks = Vec::new();
    let mut events = Vec::new();
    for t in turns.iter().copied().filter(|t| t.str("path") == "hook") {
        let id = t.str("id");
        hooks.push(id);
        let mut one = asked(t.str("chat"), id, t.str("text"), t.str("reply")).into_iter();
        events.extend(one.next());
        if let (Some(Value::Str(input)), Some(Value::Str(output))) =
            (t.get("source"), t.get("outside"))
        {
            events.push(HookEvent::ToolUsed(ToolUse {
                session: session(t.str("chat")),
                turn: id.as_bytes().to_vec(),
                kind: ToolKind::WebFetch,
                input: ToolPart {
                    form: Form::Text,
                    bytes: input.as_bytes().to_vec(),
                },
                output: ToolPart {
                    form: Form::Text,
                    bytes: output.as_bytes().to_vec(),
                },
            }));
        }
        events.extend(one);
    }
    if hooks.is_empty() {
        return BTreeMap::new();
    }
    events.push(end(turns[0].str("chat")));
    let ids = w.events(events);
    let written: Vec<_> = ids
        .into_iter()
        .filter(|rid| w.vault().facts().by_id(rid).unwrap().record.kind == Kind::Turn)
        .collect();
    assert_eq!(written.len(), hooks.len(), "one witnessed reply per hook");
    hooks.into_iter().zip(written).collect()
}

struct Count<'a, T: ?Sized> {
    from: &'a T,
    n: Cell<usize>,
}

impl<'a, T: ?Sized> Count<'a, T> {
    fn new(from: &'a T) -> Self {
        Self {
            from,
            n: Cell::new(0),
        }
    }
}

impl<T: TextSource + ?Sized> TextSource for Count<'_, T> {
    fn parts(&self, record: &RecordId) -> Result<Option<Vec<(Form, String)>>, RecallError> {
        self.n.set(self.n.get() + 1);
        self.from.parts(record)
    }
}

impl<T: Verifier + ?Sized> Verifier for Count<'_, T> {
    fn verified(&self, record: &RecordId) -> Result<bool, RecallError> {
        self.n.set(self.n.get() + 1);
        self.from.verified(record)
    }
}

fn micros<T>(f: impl FnOnce() -> T) -> (T, u128) {
    let start = Instant::now();
    let value = black_box(f());
    (value, start.elapsed().as_micros())
}

#[derive(Default)]
struct Samples {
    plain: Vec<u128>,
    range: Vec<u128>,
    builds: Vec<u128>,
    selections: Vec<u128>,
    flat_rows: usize,
    question_rows: usize,
    placed_project: usize,
    searches: usize,
    comparisons: usize,
    postings: usize,
    checks: usize,
    texts: usize,
    max_rows: usize,
}

impl Samples {
    fn report(&mut self, series: &str) {
        let spread = |values: &mut [u128]| {
            values.sort_unstable();
            (
                values[(values.len() - 1) / 2],
                values[(values.len() * 95).div_ceil(100) - 1],
            )
        };
        let plain = spread(&mut self.plain);
        let range = spread(&mut self.range);
        let builds = spread(&mut self.builds);
        let selects = spread(&mut self.selections);
        eprintln!(
            "{series} samples={} max_rows={} rows={} question_rows={} placed_project={} searches={} comparisons={} postings={} checked={} texts={} flat={plain:?} range={range:?} build={builds:?} select={selects:?}",
            self.plain.len(), self.max_rows, self.flat_rows, self.question_rows, self.placed_project, self.searches, self.comparisons,
            self.postings, self.checks, self.texts,
        );
    }
}

fn measure(
    w: &World,
    ask: &Asked,
    list: &Predicates,
    project: &[Accepted],
    hits: &[Hit],
    question: Option<&str>,
    out: &mut Samples,
) {
    let rows: Vec<_> = project
        .iter()
        .map(|accepted| RangeFact {
            accepted,
            from: None,
            project: true,
        })
        .collect();
    let questions: Vec<_> = question.into_iter().map(QuestionRange::Predicate).collect();
    measure_candidates(
        w,
        ask,
        list,
        &Given {
            conflicts: &[],
            lasting: &[],
            project,
            hits,
        },
        &rows,
        &questions,
        out,
    );
}

fn measure_candidates(
    w: &World,
    ask: &Asked,
    list: &Predicates,
    given: &Given<'_>,
    rows: &[RangeFact<'_>],
    questions: &[QuestionRange<'_>],
    out: &mut Samples,
) {
    let texts = Texts(w.vault());
    let texts = Count::new(&texts);
    let verify = Count::new(w.vault());
    let from = Reads {
        state: &w.state,
        index: &w.ix,
        texts: &texts,
        verify: &verify,
        list,
    };
    let key = w.vault().term_key();
    let (index, build) = micros(|| ProjectRanges::new(rows, key, &ask.scope, &from).unwrap());
    let ranged = RangedGiven {
        conflicts: given.conflicts,
        lasting: given.lasting,
        hits: given.hits,
        project: &index,
        questions,
    };
    let plain = || micros(|| assemble(ask, &SHARES, given, &from).unwrap());
    let ranges = || micros(|| assemble_ranges(ask, &SHARES, &ranged, &from).unwrap());
    let reads = || (verify.n.replace(0), texts.n.replace(0));
    let ((list_set, flat), ((range_set, work), range), first, second) =
        if out.plain.len().is_multiple_of(2) {
            let a = plain();
            let first = reads();
            let b = ranges();
            (a, b, first, reads())
        } else {
            let b = ranges();
            let first = reads();
            let a = plain();
            (a, b, first, reads())
        };
    assert_eq!(first, second);
    assert_eq!(list_set.text(), range_set.text());
    assert_eq!(given.project.len(), work.rows);
    let ((_, lookup), selection) = micros(|| index.select(questions));
    assert_eq!(lookup, work);
    out.selections.push(selection);
    out.question_rows += work.rows - rows.iter().filter(|row| row.project).count();
    out.placed_project += list_set
        .placed
        .iter()
        .filter(|item| item.class == Class::Project)
        .count();
    out.plain.push(flat);
    out.range.push(range);
    out.builds.push(build);
    out.max_rows = out.max_rows.max(work.rows);
    out.flat_rows += work.rows;
    out.searches += work.searches;
    out.comparisons += work.comparisons;
    out.postings += work.postings;
    out.checks += first.0;
    out.texts += first.1;
}

fn run(seed: u64, periods: u64) -> (u64, usize, usize) {
    let person = generate(&Params {
        seed,
        periods,
        ..Params::default()
    });
    let turns = by_period(&person, "turn");
    let events = by_period(&person, "event");
    let probes = by_period(&person, "probe");
    let mut w = World::new();
    let mut acts = Acts::default();
    let mut reader = stated::Reader::default();
    let mut base_sources = Vec::new();
    let mut pending = Vec::new();
    let mut v0_seen = BTreeSet::new();
    let mut v1_seen = BTreeSet::new();
    let mut zero = Samples::default();
    let mut one = Samples::default();
    let mut current = Samples::default();
    let rule = pneuma_lasting_facts::valid_time::candidate().unwrap();
    for period in 0..periods {
        let records = capture(&mut w, period, &turns[&period]);
        pending.extend(records.values().cloned());
        acts.write(
            &mut w,
            &records,
            events.get(&period).map_or(&[], Vec::as_slice),
        );

        let Some(probe) = probes.get(&period).and_then(|p| p.first()) else {
            continue;
        };
        let time = Timestamp {
            secs: T0 + (i64::try_from(period).unwrap() + 1) * PERIOD - 1,
            nanos: 0,
        };
        let ask = Asked {
            scope: caller(HERE).read_scope(),
            now: period_of(time),
            budget: 1024,
        };
        let question = probe.str("text");
        let hits = match recall(
            &w.ix,
            &w.state,
            w.vault(),
            &Query::new(question),
            &caller(HERE),
            time,
        )
        .unwrap()
        {
            Reply::Answered(a) => a.answer.hits,
            Reply::Refused(why) => panic!("refused: {why:?}"),
        };
        let texts = Texts(w.vault());
        let from = Sources {
            standing: &w.state,
            texts: &texts,
            verify: w.vault(),
        };
        pending.sort_by_key(|id| w.vault().facts().by_id(id).unwrap().seq);
        for id in pending.drain(..) {
            reader.note(&id, "hook", &from).unwrap();
            if !derive(&id, &PREDICATES, &from).unwrap().is_empty() {
                base_sources.push(id);
            }
        }
        let base: Vec<_> = base_sources
            .iter()
            .flat_map(|id| derive(id, &PREDICATES, &from).unwrap())
            .collect();
        v0_seen.extend(base.iter().map(|a| a.fact.id()));
        let allowed = reader
            .read(
                &VaultArm {
                    state: w.state.clone(),
                },
                &from,
                &rule,
                period * 4,
                ask.now,
            )
            .unwrap();
        v1_seen.extend(allowed.iter().map(|h| h.accepted.fact.id()));
        let held: Vec<_> = allowed
            .iter()
            .filter(|h| h.by_word)
            .map(|h| h.accepted.clone())
            .collect();
        let witnessed: Vec<_> = allowed.into_iter().map(|h| h.accepted).collect();

        measure(&w, &ask, &PREDICATES, &base, &hits, None, &mut zero);
        measure(
            &w,
            &ask,
            &stated::PREDICATES,
            &witnessed,
            &hits,
            stated::asks(question),
            &mut one,
        );
        measure(
            &w,
            &ask,
            &stated::PREDICATES,
            &held,
            &hits,
            stated::asks(question),
            &mut current,
        );
    }
    zero.report(&format!("seed={seed} periods={periods} revision=0"));
    one.report(&format!(
        "seed={seed} periods={periods} revision=1-witnessed"
    ));
    current.report(&format!("seed={seed} periods={periods} revision=1-current"));
    eprintln!(
        "seed={seed} periods={periods} sources={} prior={} revised={}",
        reader.sources(),
        v0_seen.len(),
        v1_seen.len()
    );
    (reader.sources(), v0_seen.len(), v1_seen.len())
}

#[test]
#[ignore = "replays the four long synthetic histories and measures local time"]
fn measure_list_and_ranges_on_the_four_eval_histories() {
    let mut sources = 0;
    let mut previous = 0;
    let mut revised = 0;
    for seed in [47, 1] {
        for periods in [92, 276] {
            let (rows, v0, v1) = run(seed, periods);
            sources += rows;
            previous += v0;
            revised += v1;
        }
    }
    assert_eq!(previous, 0);
    assert_eq!((sources, revised), (843, 843));
}

/// A separate witnessed fixture. Each person has a residence and a visit,
/// so each query leg must apply both the subject and predicate bounds.
fn capture_people(w: &mut World, first: usize, end_at: usize) {
    for resident in first..end_at {
        let id = format!("resident-{resident}");
        let home = format!("Resident{resident} lives in Vale{resident}.");
        let visit = format!("Resident{resident} visits Elm{resident}.");
        let mut events = asked(&id, "home", "Record a residence.", &home);
        events.extend(asked(&id, "visit", "Record a visit.", &visit));
        events.extend(asked(&id, "end", "Close the note.", "It is closed."));
        events.push(end(&id));
        w.events(events);
    }
}

#[test]
#[ignore = "measures local timings for a populated question-range fixture"]
fn measure_question_only_rows_with_intersected_axes() {
    const QUESTIONS: usize = 24;
    let mut w = World::of(chat(
        "project",
        "Record a birthplace.",
        "Keeper was born in Ash.",
    ));
    let mut prior = 0;
    for residents in [16, 48, 128] {
        capture_people(&mut w, prior, residents);
        prior = residents;

        let vault = w.vault();
        let texts = Texts(vault);
        let ask = Asked {
            scope: caller(HERE).read_scope(),
            now: period_of(Timestamp { secs: T0, nanos: 0 }),
            budget: 1024,
        };
        let scoped = InScope {
            index: &w.ix,
            scope: ask.scope.clone(),
            verify: vault,
        };
        let key = vault.term_key();
        let log = vault.facts();
        let read = scoped.read(log, &w.state, &texts, key, 0).unwrap();
        let mut placement = read.questions();
        let snapshot = Snapshot::read(log, &w.state, &texts, &scoped, key, &[]).unwrap();
        // Resolve the entire cut before any part of the question can
        // narrow it. A competing value would stay unresolved here.
        let current = snapshot.on(0).unwrap();
        assert_eq!(current.all().len(), 2 * residents + 1);
        let source = Sources {
            standing: &w.state,
            texts: &texts,
            verify: &scoped,
        };
        let accepted: Vec<_> = current
            .all()
            .iter()
            .map(|row| {
                check(&row.claim.fact, row.claim.by, &PREDICATES, &source)
                    .unwrap()
                    .unwrap()
            })
            .collect();
        let rows: Vec<_> = current
            .all()
            .iter()
            .zip(&accepted)
            .map(|(row, accepted)| RangeFact {
                accepted,
                from: row.claim.from,
                project: accepted.fact.subject == "Keeper",
            })
            .collect();
        let ordinary: BTreeSet<_> = rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.project)
            .map(|(offset, _)| offset)
            .collect();
        assert_eq!(ordinary.len(), 1);
        let project: Vec<_> = ordinary.iter().map(|&i| accepted[i].clone()).collect();
        let mut without = Samples::default();
        let mut across = Samples::default();

        for sample in 0..QUESTIONS {
            let a = (sample * 5) % residents;
            let b = (a + 1 + sample % (residents - 1)) % residents;
            let question = if sample.is_multiple_of(2) {
                format!("Where do Resident{a} and Resident{b} live now?")
            } else {
                format!("Which towns are home to Resident{a} and Resident{b} today?")
            };
            let placed = placement.ask(&question).unwrap();
            assert_eq!(placed.claims().len(), 2);
            assert_eq!(placed.ranges().len(), 2);
            let text = Path::new(1, 0, 0).unwrap();
            let queries: Vec<_> = placed
                .ranges()
                .iter()
                .map(|leg| {
                    let mut region = leg.range.clone();
                    assert!(region.subject.is_some() && region.predicate.is_some());
                    // The experiment is in a text workspace. Both residence
                    // and visit witnesses live under its Text block.
                    region.place = Some(At::Under(text));
                    region
                })
                .collect();
            let questions: Vec<_> = queries
                .iter()
                .map(|range| QuestionRange::Axes {
                    range,
                    include_undated: false,
                })
                .collect();
            // The flat control uses the independent slot-by-slot filter
            // over the same resolved rows. It receives the same union.
            let mut selected = ordinary.clone();
            for query in &queries {
                selected.extend(current.filter(query));
            }
            assert_eq!(selected.len(), 3);
            let widened: Vec<_> = selected.into_iter().map(|i| accepted[i].clone()).collect();
            let measure = |project, ranges, samples: &mut Samples| {
                measure_candidates(
                    &w,
                    &ask,
                    &PREDICATES,
                    &Given {
                        conflicts: &[],
                        lasting: &[],
                        project,
                        hits: &[],
                    },
                    &rows,
                    ranges,
                    samples,
                );
            };
            if sample.is_multiple_of(2) {
                measure(&project, &[], &mut without);
                measure(&widened, &questions, &mut across);
            } else {
                measure(&widened, &questions, &mut across);
                measure(&project, &[], &mut without);
            }
        }
        assert_eq!(without.question_rows, 0);
        assert_eq!(without.placed_project, QUESTIONS);
        assert_eq!(across.question_rows, 2 * QUESTIONS);
        assert_eq!(across.placed_project, 3 * QUESTIONS);
        assert_eq!(without.searches, 26 * QUESTIONS);
        assert_eq!(across.searches - without.searches, 6 * QUESTIONS);
        without.report(&format!("fixture_rows={} revision=0 ordinary", rows.len()));
        across.report(&format!("fixture_rows={} revision=0 questions", rows.len()));
    }
}
