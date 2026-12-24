//! E59-T04. Exercise the layouts against a scan over checked, resolved
//! claims from fresh synthetic vaults.
#![allow(clippy::unwrap_used)]
mod harness;

use harness::*;
use pneuma_capture::{ActKind, Flag, HookEvent};
use pneuma_lasting_facts::axes::{
    At, Axes, Columns, Error, Path, Predicate, Query, Rows, Snapshot, Subject, Tree,
};
use pneuma_lasting_facts::derived::{Fact, Proposer, PREDICATES};
use pneuma_lasting_facts::prompt_pairs::PromptIndex;
use pneuma_lasting_facts::valid_time::LAST_DAY;
use pneuma_recall::ExactIndex;
use pneuma_state::State;
use pneuma_vault::Key;

fn read(w: &World) -> Snapshot<'_> {
    let v = w.vault();
    Snapshot::read(v.facts(), &w.state, &Texts(v), v, v.term_key(), &[]).unwrap()
}

fn compare(rows: &Rows<'_>, queries: impl IntoIterator<Item = Query>) {
    let axes = Axes::new(rows);
    let columns = Columns::new(rows);
    let tree = Tree::new(rows);
    for q in queries {
        let expected = rows.filter(&q);
        assert_eq!(axes.find(&q), expected, "axes {q:?}");
        assert_eq!(columns.find(&q), expected, "columns {q:?}");
        assert_eq!(tree.find(&q), expected, "tree {q:?}");
    }
}

#[test]
fn under_and_exact_match_the_slot_filter_for_all_18278_paths() {
    let w = World::of(chat(
        "a",
        "places",
        "Al lives in Cove. Bo visits Port. Cy leaves Pine.",
    ));
    let read = read(&w);
    let rows = read.on(LAST_DAY).unwrap();
    assert_eq!(rows.all().len(), 3);
    assert!(rows.all().iter().all(|r| !r.places.is_empty()));
    let paths = Path::all();
    assert_eq!(paths.len(), 18_278);
    compare(
        &rows,
        paths.into_iter().flat_map(|p| {
            [At::Exactly(p), At::Under(p)].map(|place| Query {
                place: Some(place),
                ..Query::default()
            })
        }),
    );
}

#[test]
fn subject_spelling_and_keys_are_exact_and_the_predicate_is_closed() {
    let w = World::of(chat("a", "places", "Al lives in Cove. al lives in Port."));
    let key = w.vault().term_key();
    let al = Subject::of(key, "Al");
    assert_ne!(al, Subject::of(key, "al"));
    assert_ne!(al, Subject::of(&Key::new(&[7; 32]).unwrap(), "Al"));
    assert_eq!(Predicate::of("new-reading"), None);
    let read = read(&w);
    let rows = read.on(0).unwrap();
    assert_eq!(rows.all().len(), 2);
    let q = Query {
        subject: Some(al..=al),
        ..Query::default()
    };
    let ids = Axes::new(&rows).find(&q);
    assert_eq!(ids.len(), 1);
    assert_eq!(rows.all()[ids[0]].claim.fact.value, "Cove");
    compare(&rows, [q]);
}

#[test]
fn a_day_of_zero_is_distinct_from_undated_and_conflict_gives_no_posting() {
    let mut w = World::of(chat("a", "where", "Al visits Pine. Bo visits Pine."));
    w.events(chat("b", "move", "From day 0, Al visits Port."));
    w.events(chat("c", "move", "From day 4, Al visits Elm."));
    w.events(chat("d", "conflict", "From day 4, Al visits Ash."));
    w.events(chat("e", "retract", "Retracted: Bo visits Pine."));
    w.events(chat(
        "f",
        "late",
        &format!("From day {LAST_DAY}, Cal visits Cove."),
    ));
    w.events(chat("g", "undated", "Dee visits Fir."));
    let read = read(&w);
    for (day, expected) in [
        (0, vec!["Fir", "Port"]),
        (3, vec!["Fir", "Port"]),
        (4, vec!["Fir"]),
        (LAST_DAY, vec!["Cove", "Fir"]),
    ] {
        let rows = read.on(day).unwrap();
        let mut values: Vec<_> = rows
            .all()
            .iter()
            .map(|r| r.claim.fact.value.as_str())
            .collect();
        values.sort();
        assert_eq!(values, expected);
        let since = |lo, hi| Query {
            day: Some(lo..=hi),
            ..Query::default()
        };
        let axes = Axes::new(&rows);
        assert_eq!(axes.find(&since(0, 0)).len(), usize::from(day < 4));
        assert_eq!(
            axes.find(&since(LAST_DAY, LAST_DAY)).len(),
            usize::from(day == LAST_DAY)
        );
        compare(
            &rows,
            [
                Query::default(),
                since(0, 0),
                since(4, 3),
                since(0, LAST_DAY),
                since(LAST_DAY, LAST_DAY),
            ],
        );
    }
}

#[test]
fn a_taint_withdrawal_or_erasure_removes_the_fact_on_rebuild_even_for_an_earlier_day() {
    let reply = "From day 1, Al visits Pine.";
    for change in ["taint", "withdraw", "erase"] {
        let mut w = World::of(chat("a", "where", reply));
        let record = w.reply(reply);
        let previous = w.state.clone();
        assert_eq!(read(&w).on(1).unwrap().all().len(), 1);
        match change {
            "taint" => {
                w.events(vec![HookEvent::TurnFlagged(Flag {
                    session: session("a"),
                    record,
                })]);
            }
            "withdraw" => w.act(&record, ActKind::Withdraw).unwrap(),
            _ => w.erase(&record),
        }
        let v = w.vault();
        assert!(matches!(
            Snapshot::read(v.facts(), &previous, &Texts(v), v, v.term_key(), &[]),
            Err(Error::DifferentHead)
        ));
        let read = read(&w);
        let rows = read.on(1).unwrap();
        assert!(rows.all().is_empty(), "{change}");
        compare(
            &rows,
            [
                Query::default(),
                Query {
                    day: Some(0..=1),
                    ..Query::default()
                },
            ],
        );
    }
}

#[test]
fn proposal_order_and_log_replay_leave_identical_bytes_and_every_citation_is_checked() {
    let mut w = World::of(chat("a", "where", "Al visits Pine. Bo leaves Elm."));
    w.events(chat("b", "where", "Bo leaves Elm. Al visits Pine."));
    let mut proposals = Vec::new();
    {
        let read = read(&w);
        let rows = read.on(1).unwrap();
        for name in ["Al", "Bo"] {
            let mut facts = rows
                .all()
                .iter()
                .filter(|r| r.claim.fact.subject == name)
                .map(|r| r.claim.fact.clone());
            let mut fact = facts.next().unwrap();
            fact.rests_on.extend(facts.next().unwrap().rests_on);
            proposals.push((fact, Proposer::Model));
        }
    }
    let bytes = |w: &World, input: &[(Fact, Proposer)], expected| {
        let v = w.vault();
        let read = Snapshot::read(v.facts(), &w.state, &Texts(v), v, v.term_key(), input).unwrap();
        let rows = read.on(1).unwrap();
        assert_eq!(rows.all().len(), expected);
        compare(&rows, [Query::default()]);
        Axes::new(&rows).bytes()
    };
    let original = bytes(&w, &proposals, 6);
    proposals.reverse();
    proposals.push(proposals[0].clone());
    assert_eq!(original, bytes(&w, &proposals, 6));
    w.ix = ExactIndex::new(w.vault().term_key());
    w.prompts = PromptIndex::new(w.vault().term_key());
    w.state = State::new(pneuma_decide::shipped().unwrap());
    w.catch_up();
    assert_eq!(original, bytes(&w, &proposals, 6));
    let id = w.reply("Al visits Pine. Bo leaves Elm.");
    w.act(&id, ActKind::Withdraw).unwrap();
    assert_eq!(bytes(&w, &proposals, 2), bytes(&w, &[], 2));
}

#[test]
fn generated_facts_and_all_axis_subsets_agree_with_a_plain_scan() {
    // Reproducible property sweep. Generate the sources, not the index.
    for seed in [1u64, 47, 631, 902] {
        let mut draw = seed;
        let mut next = || {
            draw = draw.wrapping_mul(6364136223846793005).wrapping_add(1);
            draw >> 32
        };
        let mut w = World::new();
        for batch in 0..4 {
            let mut sentences = Vec::new();
            for i in 0..6 {
                let p = &PREDICATES.entries[(next() as usize) % 6];
                let sentence = p.wordings[0]
                    .replace("{subject}", &format!("Name{batch}x{i}"))
                    .replace("{value}", &format!("Port{}", next() % 8));
                sentences.push(format!("From day {}, {sentence}", next() % 21));
            }
            w.events(chat(&format!("s{batch}"), "facts", &sentences.join(" ")));
        }
        let read = read(&w);
        let rows = read.on(20).unwrap();
        assert_eq!(rows.all().len(), 24);
        let mut queries = Vec::new();
        for r in rows.all() {
            let day = r.claim.from.unwrap();
            let place = r.places[0];
            for mask in 0..16 {
                queries.push(Query {
                    place: (mask & 1 != 0).then_some(At::Under(place)),
                    subject: (mask & 2 != 0).then_some(r.subject..=r.subject),
                    predicate: (mask & 4 != 0).then_some(r.predicate..=r.predicate),
                    day: (mask & 8 != 0).then_some(day..=day),
                });
            }
            for _ in 0..20 {
                let other = &rows.all()[next() as usize % rows.all().len()];
                queries.push(Query {
                    place: (next() % 2 == 0).then_some(At::Exactly(place)),
                    subject: Some(r.subject..=other.subject),
                    predicate: Some(r.predicate..=other.predicate),
                    day: Some(next() % 21..=next() % 21),
                });
            }
        }
        compare(&rows, queries);
    }
}

#[test]
fn a_matching_paste_prompt_or_failed_vault_check_cannot_admit_a_fact() {
    let reply = "Al lives in Pine.";
    let mut w = World::of(chat("a", "Bo lives in Port.", reply));
    w.events(vec![HookEvent::PasteReceived(pneuma_capture::Paste {
        session: session("b"),
        id: b"p01".to_vec(),
        bytes: b"Cy lives in Elm.".to_vec(),
    })]);
    let read = read(&w);
    let rows = read.on(0).unwrap();
    assert_eq!(rows.all().len(), 1);
    assert_eq!(rows.all()[0].claim.fact.subject, "Al");
    let v = w.vault();
    let checks = w.checks(&[&w.reply(reply)]);
    let denied =
        Snapshot::read(v.facts(), &w.state, &Texts(v), &checks, v.term_key(), &[]).unwrap();
    let empty = denied.on(0).unwrap();
    assert!(empty.all().is_empty());
    compare(&empty, [Query::default()]);
}
