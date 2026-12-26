//! E59-T07. Project checked facts from a synthetic vault into each layout.
#![allow(clippy::unwrap_used)]
mod harness;

use harness::{chat, session, Texts, World};
use pneuma_capture::{Flag, HookEvent};
use pneuma_lasting_facts::axes::{
    At, Axes, Columns, Error, Path, Predicate, Query, Rows, Snapshot, Subject, Tree,
};
use pneuma_lasting_facts::derived::{
    check, derive, Entry, Predicates, Proposer, Sources, PREDICATES,
};
use pneuma_lasting_facts::valid_time::Claim;
use pneuma_profile::{FactLog, Kind, Seq};
use pneuma_state::State;

// The first added entry and its position in E59-T09's revised list.
const REVISED: Predicates = Predicates {
    version: "lasting-facts-predicates/1",
    entries: &[
        PREDICATES.entries[0],
        PREDICATES.entries[1],
        PREDICATES.entries[2],
        PREDICATES.entries[3],
        PREDICATES.entries[4],
        PREDICATES.entries[5],
        Entry {
            name: "allergy",
            wordings: &[
                "Noted: {subject} allergy is {value}.",
                "Yes, {subject} allergy is {value}.",
                "Updated: {subject} allergy is now {value}.",
                "Corrected: {subject} allergy is {value}.",
            ],
        },
    ],
};

fn compare(rows: &Rows<'_>, queries: impl IntoIterator<Item = (Query, Vec<usize>)>) {
    let axes = Axes::new(rows);
    let columns = Columns::new(rows);
    let tree = Tree::new(rows);
    for (q, expected) in queries {
        assert_eq!(rows.filter(&q), expected, "scan {q:?}");
        assert_eq!(axes.find(&q), expected, "axes {q:?}");
        assert_eq!(columns.find(&q), expected, "columns {q:?}");
        assert_eq!(tree.find(&q), expected, "tree {q:?}");
    }
}

fn payload(rows: &Rows<'_>) -> (usize, usize, usize) {
    (
        Axes::new(rows).payload_bytes(),
        Columns::new(rows).payload_bytes(),
        Tree::new(rows).payload_bytes(),
    )
}

#[test]
fn predicate_positions_are_versioned_and_closed() {
    assert_eq!(
        Predicate::of("visits"),
        Predicate::in_list(&PREDICATES, "visits")
    );
    assert!(Predicate::of("visits").unwrap() < Predicate::in_list(&REVISED, "visits").unwrap());
    assert!(
        Predicate::in_list(&REVISED, "visits").unwrap()
            < Predicate::in_list(&REVISED, "allergy").unwrap()
    );
    assert_eq!(Predicate::of("allergy"), None);
    assert_eq!(Predicate::in_list(&REVISED, "Allergy"), None);
    for version in [
        "other/1",
        "lasting-facts-predicates/",
        "lasting-facts-predicates/+1",
        "lasting-facts-predicates/01",
        "lasting-facts-predicates/65536",
    ] {
        assert_eq!(
            Predicate::in_list(&Predicates { version, ..REVISED }, "allergy"),
            None
        );
    }
}

#[test]
fn checked_rows_keep_input_offsets_and_match_the_scan() {
    let al = "Noted: Al allergy is Pine.";
    let second = "Yes, Al allergy is Pine.";
    let bo = "Bo visits Cove.";
    let w = World::of(
        chat("a", "allergy", al)
            .into_iter()
            .chain(chat("b", "confirm", second))
            .chain(chat("c", "travel", bo))
            .collect(),
    );
    let v = w.vault();
    let sources = Sources {
        standing: &w.state,
        texts: &Texts(v),
        verify: v,
    };
    let from = |reply| {
        derive(&w.reply(reply), &REVISED, &sources)
            .unwrap()
            .remove(0)
    };
    let mut both = from(al).fact;
    both.rests_on.extend(from(second).fact.rests_on);
    let al = check(&both, Proposer::Model, &REVISED, &sources)
        .unwrap()
        .unwrap();
    assert_eq!(al.cited.len(), 2);
    let facts = [al.clone(), from(bo), al];
    let rows = Rows::from_checked(&w.state, v.term_key(), &REVISED, &facts).unwrap();
    assert_eq!(rows.all().len(), facts.len());
    for (row, fact) in rows.all().iter().zip(&facts) {
        assert_eq!(row.claim, Claim::of(fact));
        assert_eq!(row.id, row.claim.id());
        let primary_places = fact
            .cited
            .iter()
            .map(|cited| {
                let place = &w
                    .state
                    .record(&cited.record)
                    .unwrap()
                    .place
                    .as_ref()
                    .unwrap()
                    .place;
                Path::of_place(pneuma_lattice::Place::parse(place).unwrap())
            })
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(row.places, primary_places.into_iter().collect::<Vec<_>>());
    }
    assert_eq!(rows.all()[0], rows.all()[2]);

    let al = &rows.all()[0];
    let bo = &rows.all()[1];
    assert!(!al.places.is_empty());
    assert_eq!(bo.places.len(), 1);
    let places = 2 * al.places.len() + 1;
    assert_eq!(
        payload(&rows),
        (52 * 3 + 10 * places, 55 * places, 55 * places)
    );

    let absent_place = Path::all()
        .into_iter()
        .find(|p| !al.places.contains(p) && !bo.places.contains(p))
        .unwrap();
    let rev_zero = Predicate::of("visits").unwrap();
    let absent_subject = Subject::of(v.term_key(), "Cy");
    let mut queries = vec![
        (Query::default(), vec![0, 1, 2]),
        (
            Query {
                place: Some(At::Exactly(absent_place)),
                ..Query::default()
            },
            vec![],
        ),
        (
            Query {
                subject: Some(absent_subject..=absent_subject),
                ..Query::default()
            },
            vec![],
        ),
        (
            Query {
                predicate: Some(rev_zero..=rev_zero),
                ..Query::default()
            },
            vec![],
        ),
        (
            Query {
                predicate: Some(bo.predicate..=bo.predicate),
                ..Query::default()
            },
            vec![1],
        ),
    ];
    for &place in &al.places {
        for at in [At::Exactly(place), At::Under(place)] {
            for day in [None, Some(0..=u64::MAX)] {
                let expected = if day.is_none() { vec![0, 2] } else { vec![] };
                queries.push((
                    Query {
                        place: Some(at),
                        subject: Some(al.subject..=al.subject),
                        predicate: Some(al.predicate..=al.predicate),
                        day,
                    },
                    expected,
                ));
            }
        }
    }
    compare(&rows, queries);
}

#[test]
fn unplaced_facts_have_no_place_posting_and_empty_layouts_have_no_payload() {
    let reply = "Noted: Al allergy is Pine.";
    let w = World::of(chat("a", "allergy", reply));
    let v = w.vault();
    let id = w.reply(reply);
    let log = v.facts();
    let place_at = log
        .upto(w.state.head())
        .iter()
        .find(|item| item.record.kind == Kind::PlaceClaim && item.record.subject.key == id.as_str())
        .unwrap()
        .seq;
    let early = State::as_of(log, Seq(place_at.0 - 1), pneuma_decide::shipped().unwrap()).unwrap();
    assert!(early.record(&id).unwrap().place.is_none());
    let sources = Sources {
        standing: &early,
        texts: &Texts(v),
        verify: v,
    };
    let facts = derive(&id, &REVISED, &sources).unwrap();
    let rows = Rows::from_checked(&early, v.term_key(), &REVISED, &facts).unwrap();
    assert_eq!(rows.all().len(), 1);
    let row = &rows.all()[0];
    assert!(row.places.is_empty());
    let place = Path::all()[0];
    compare(
        &rows,
        [
            (
                Query {
                    predicate: Some(row.predicate..=row.predicate),
                    ..Query::default()
                },
                vec![0],
            ),
            (
                Query {
                    place: Some(At::Under(place)),
                    ..Query::default()
                },
                vec![],
            ),
        ],
    );
    assert_eq!(payload(&rows), (52, 55, 55));
    let empty = Rows::from_checked(&early, v.term_key(), &REVISED, &[]).unwrap();
    compare(&empty, [(Query::default(), vec![])]);
    assert_eq!(payload(&empty), (0, 0, 0));
}

#[test]
fn checked_rows_refuse_a_different_head_list_or_source() {
    let reply = "Noted: Al allergy is Pine.";
    let mut w = World::of(chat("a", "allergy", reply));
    let id = w.reply(reply);
    let mut facts = {
        let v = w.vault();
        let sources = Sources {
            standing: &w.state,
            texts: &Texts(v),
            verify: v,
        };
        let mut facts = derive(&id, &REVISED, &sources).unwrap();
        let key = v.term_key();
        assert!(matches!(
            Rows::from_checked(&w.state, key, &PREDICATES, &facts),
            Err(Error::DifferentList)
        ));
        let missing = Predicates {
            entries: PREDICATES.entries,
            ..REVISED
        };
        assert!(matches!(
            Rows::from_checked(&w.state, key, &missing, &facts),
            Err(Error::UnknownPredicate)
        ));
        facts[0].read = Seq(w.state.head().0 + 1);
        assert!(matches!(
            Rows::from_checked(&w.state, key, &REVISED, &facts),
            Err(Error::DifferentHead)
        ));
        facts[0].read = w.state.head();
        let mut missing_cite = facts[0].clone();
        missing_cite.cited.clear();
        assert!(matches!(
            Rows::from_checked(&w.state, key, &REVISED, &[missing_cite]),
            Err(Error::InvalidCitation)
        ));
        facts
    };
    w.events(vec![HookEvent::TurnFlagged(Flag {
        session: session("a"),
        record: id,
    })]);
    let key = w.vault().term_key();
    assert!(matches!(
        Rows::from_checked(&w.state, key, &REVISED, &facts),
        Err(Error::DifferentHead)
    ));
    // Relabelling the old check with the new head cannot make taint pass.
    facts[0].read = w.state.head();
    assert!(matches!(
        Rows::from_checked(&w.state, key, &REVISED, &facts),
        Err(Error::InvalidCitation)
    ));
}

#[test]
fn dated_snapshot_has_a_real_day_posting() {
    let w = World::of(chat("a", "visit", "From day 0, Al visits Cove."));
    let v = w.vault();
    let snapshot = Snapshot::read(v.facts(), &w.state, &Texts(v), v, v.term_key(), &[]).unwrap();
    let rows = snapshot.on(0).unwrap();
    assert_eq!(rows.all().len(), 1);
    assert_eq!(rows.all()[0].claim.from, Some(0));
    assert_eq!(payload(&rows), (78, 55, 55));
    compare(
        &rows,
        [
            (
                Query {
                    day: Some(0..=0),
                    ..Query::default()
                },
                vec![0],
            ),
            (
                Query {
                    day: Some(1..=u64::MAX),
                    ..Query::default()
                },
                vec![],
            ),
        ],
    );
}
