//! E59-T04. Compare unions with independently filtering each checked row.
#![allow(clippy::unwrap_used)]
mod harness;

use harness::*;
use pneuma_lasting_facts::axes::{At, Axes, Columns, Query, Rows, Snapshot, Subject, Tree};

fn snapshot(w: &World) -> Snapshot<'_> {
    let v = w.vault();
    Snapshot::read(v.facts(), &w.state, &Texts(v), v, v.term_key(), &[]).unwrap()
}

fn compare(rows: &Rows<'_>, qs: &[Query]) -> Vec<usize> {
    let mut expected = Vec::new();
    let mut columns = Vec::new();
    let mut tree = Vec::new();
    let c = Columns::new(rows);
    let t = Tree::new(rows);
    for q in qs {
        expected.extend(rows.filter(q));
        columns.extend(c.find(q));
        tree.extend(t.find(q));
    }
    for v in [&mut expected, &mut columns, &mut tree] {
        v.sort_unstable();
        v.dedup();
    }
    let got = Axes::new(rows).find_any(qs);
    assert_eq!(got, expected);
    assert_eq!(got, columns);
    assert_eq!(got, tree);
    got
}

#[test]
fn the_union_of_two_conjunctions_cannot_invent_a_cross_pair() {
    let w = World::of(chat(
        "a",
        "where",
        "Al lives in Cove. Al visits Pine. Bo lives in Port. Bo visits Elm.",
    ));
    let snap = snapshot(&w);
    let rows = snap.on(0).unwrap();
    assert_eq!(rows.all().len(), 4);
    let make = |value: &str| {
        let r = rows
            .all()
            .iter()
            .find(|r| r.claim.fact.value == value)
            .unwrap();
        Query {
            place: Some(At::Under(r.places[0])),
            subject: Some(r.subject..=r.subject),
            predicate: Some(r.predicate..=r.predicate),
            day: None,
        }
    };
    let a = make("Cove");
    let b = make("Elm");
    let ids = compare(&rows, &[a.clone(), b.clone()]);
    assert_eq!(ids.len(), 2);
    assert!(ids
        .iter()
        .all(|&i| matches!(rows.all()[i].claim.fact.value.as_str(), "Cove" | "Elm")));
    assert_eq!(ids, compare(&rows, &[b.clone(), a.clone(), b]));
    let mut nested = a.clone();
    let Some(At::Under(path)) = a.place else {
        unreachable!()
    };
    nested.place = Some(At::Exactly(path));
    assert_eq!(compare(&rows, &[a, nested]).len(), 1);
    assert!(compare(&rows, &[]).is_empty());
    assert_eq!(compare(&rows, &[Query::default()]).len(), 4);
}

#[test]
fn multiple_subjects_keep_their_own_start_dates_and_cannot_restore_a_closed_value() {
    let mut w = World::of(chat("a", "where", "From day 1, Al lives in Cove."));
    w.events(chat("b", "where", "From day 2, Bo lives in Elm."));
    w.events(chat("c", "where", "From day 50, Al lives in Pine."));
    let key = w.vault().term_key();
    let started = |name: &str, day: u64| {
        let s = Subject::of(key, name);
        Query {
            subject: Some(s..=s),
            day: Some(day..=day),
            ..Query::default()
        }
    };
    let early = [started("Al", 1), started("Bo", 2)];
    let snap = snapshot(&w);
    assert_eq!(compare(&snap.on(20).unwrap(), &early).len(), 2);
    let now = snap.on(456).unwrap();
    let ids = compare(&now, &early);
    assert_eq!(ids.len(), 1);
    assert_eq!(now.all()[ids[0]].claim.fact.value, "Elm");
    assert!(compare(&now, &[started("Al", 2), started("Bo", 50)]).is_empty());
    assert_eq!(
        compare(&now, &[started("Bo", 2), started("Al", 50)]).len(),
        2
    );
}
