//! E59-T05. Only checked, scoped statements may widen ordinary recall.
#![allow(clippy::unwrap_used)]
mod harness;

use harness::*;
use pneuma_capture::{ActKind, Flag, HookEvent};
use pneuma_lasting_facts::axes::{Error, Predicate, Subject};
use pneuma_lasting_facts::derived::PREDICATES;
use pneuma_lasting_facts::place_question::{InScope, Placement, BASE, FORMS};
use pneuma_recall::{ExactIndex, Verifier};
use std::collections::BTreeSet;

fn scoped<'a>(index: &'a ExactIndex, verify: &'a dyn Verifier) -> InScope<'a> {
    InScope {
        index,
        scope: caller(HERE).read_scope(),
        verify,
    }
}

fn ask(w: &World, today: u64, question: &str) -> Placement {
    let v = w.vault();
    let filter = scoped(&w.ix, v);
    let read = filter
        .read(v.facts(), &w.state, &Texts(v), v.term_key(), today)
        .unwrap();
    read.questions().ask(question).unwrap()
}

fn values(p: &Placement) -> Vec<&str> {
    let mut out: Vec<_> = p.claims().iter().map(|c| c.fact.value.as_str()).collect();
    out.sort();
    out
}

#[test]
fn every_closed_predicate_has_a_question_and_matches_its_exact_subject_only() {
    assert_eq!(BASE, PREDICATES.version);
    assert_eq!(
        FORMS.iter().map(|f| f.0).collect::<BTreeSet<_>>(),
        PREDICATES.entries.iter().map(|e| e.name).collect()
    );
    let w=World::of(chat("a","details","Al is allergic to Pine. Al was born in Elm. Al leaves Port. Al lives in Cove. Al visits Oak. Al works at Ash. al lives in Fir. I am allergic to Rye. I live in Dale. I work at Bay."));
    for (name, subject, question, value) in [
        ("allergic-to", "Al", "What is Al allergic to?", "Pine"),
        ("born-in", "Al", "Where was Al born?", "Elm"),
        ("leaves", "Al", "Where does Al leave?", "Port"),
        ("lives-in", "Al", "Where does Al live?", "Cove"),
        ("lives-in", "al", "Where does al live?", "Fir"),
        ("visits", "Al", "Where does Al visit?", "Oak"),
        ("works-at", "Al", "Where does Al work?", "Ash"),
        ("allergic-to", "I", "What am I allergic to?", "Rye"),
        ("lives-in", "I", "Which city do I live in?", "Dale"),
        ("works-at", "I", "Where do I work?", "Bay"),
    ] {
        let p = ask(&w, 8, question);
        assert_eq!(values(&p), [value], "{question}");
        let q = &p.ranges()[0].range;
        let id = Subject::of(w.vault().term_key(), subject);
        let predicate = Predicate::of(name).unwrap();
        assert_eq!(q.subject, Some(id..=id));
        assert_eq!(q.predicate, Some(predicate..=predicate));
        assert!(q.day.is_none() && q.place.is_none());
    }
}

#[test]
fn on_a_day_resolves_what_held_then_even_when_it_started_earlier_or_is_undated() {
    let mut w = World::of(chat("a", "where", "From day 3, Al lives in Pine."));
    w.events(chat("b", "change", "From day 9, Al lives in Elm."));
    w.events(chat("c", "visit", "Bo visits Fir."));
    let p = ask(&w, 10, "Where did Al live on period 2 and where on day 9?");
    assert_eq!(values(&p), ["Elm", "Pine"]);
    assert_eq!(p.ranges().len(), 2);
    assert_eq!(p.ranges()[0].as_of, 8);
    assert_eq!(p.ranges()[0].range.day, Some(0..=8));
    assert_eq!(p.ranges()[1].as_of, 9);
    assert_eq!(
        values(&ask(&w, 10, "Where did Al live on day 8?")),
        ["Pine"]
    );
    assert_eq!(values(&ask(&w, 10, "Where did Al live on day 9?")), ["Elm"]);
    assert_eq!(values(&ask(&w, 8, "Where does Al live?")), ["Pine"]);
    assert_eq!(
        values(&ask(&w, 10, "Where did Bo visit on day 0?")),
        ["Fir"]
    );
    assert!(ask(&w, 10, "Where did Al live on day 2?")
        .ranges()
        .is_empty());
}

#[test]
fn missing_subject_or_unsupported_text_keeps_ordinary_recall_unchanged() {
    let w = World::of(chat("a", "where", "Al lives in Pine. Bo lives in Elm."));
    let both = ask(&w, 8, "Where do Al and Bo live now?");
    assert_eq!(both.ranges().len(), 2);
    assert_eq!(values(&both), ["Elm", "Pine"]);
    for text in [
        "Where do Al and Unknown live now?",
        "Where do Al and Al live now?",
        "Where does al live?",
        "Where does Al live",
        "Al lives in Pine.",
        "\"Where does Al live?\"",
        "Where does Al live lately?",
        "What am Al allergic to?",
        "Where did Al live on day -1?",
        "Where did Al live on day 9?",
        "Where did Al live on day 8 and where on day 4?",
        "Where did Al live on period 18446744073709551615?",
        "Where did Al live on day 18446744073709551616?",
    ] {
        let p = ask(&w, 8, text);
        let ordinary = w.shipped(text);
        assert!(p.ranges().is_empty() && p.claims().is_empty(), "{text}");
        assert_eq!(p.widen(&ordinary), ordinary);
    }
}

#[test]
fn even_a_wrong_range_can_only_append_new_candidates() {
    let mut w = World::of(chat("a", "where", "Al lives in Pine."));
    w.events(chat("b", "where", "Bo lives in Elm."));
    let al = w.reply("Al lives in Pine.");
    let bo = w.reply("Bo lives in Elm.");
    let ordinary = w.shipped("Pine");
    assert_eq!(ordinary, std::slice::from_ref(&al));
    // Deliberately hand the lookup for Bo to a caller looking for Al.
    let wrong = ask(&w, 8, "Where does Bo live?");
    assert_eq!(wrong.widen(&ordinary), [al.clone(), bo.clone()]);
    let duplicates = [al.clone(), al, bo];
    assert_eq!(wrong.widen(&duplicates), duplicates);
    let empty = ask(&w, 8, "Where does Bo work?");
    assert!(empty.claims().is_empty());
    assert_eq!(empty.widen(&ordinary), ordinary);
}

#[test]
fn only_in_scope_verified_evidence_can_supply_a_subject_or_replace_a_value() {
    let reply = "From day 1, Al lives in Pine.";
    let mut w = World::of(chat("a", "Bo lives in Port.", reply));
    w.events_in(
        ELSEWHERE,
        chat(
            "b",
            "where",
            "From day 3, Al lives in Elm. Cy lives in Fir.",
        ),
    );
    assert_eq!(values(&ask(&w, 8, "Where does Al live?")), ["Pine"]);
    for q in ["Where does Bo live?", "Where does Cy live?"] {
        assert!(ask(&w, 8, q).ranges().is_empty());
    }
    let checks = w.checks(&[&w.reply(reply)]);
    let v = w.vault();
    let filter = scoped(&w.ix, &checks);
    let read = filter
        .read(v.facts(), &w.state, &Texts(v), v.term_key(), 8)
        .unwrap();
    assert!(read
        .questions()
        .ask("Where does Al live?")
        .unwrap()
        .ranges()
        .is_empty());
    let stale = ExactIndex::new(v.term_key());
    assert!(matches!(
        scoped(&stale, v).read(v.facts(), &w.state, &Texts(v), v.term_key(), 8),
        Err(Error::DifferentHead)
    ));
}

#[test]
fn rebuilding_after_taint_withdrawal_or_erasure_removes_even_historical_matches() {
    let reply = "From day 1, Al lives in Pine.";
    let text = "Where did Al live on day 2?";
    for action in ["taint", "withdraw", "erase"] {
        let mut w = World::of(chat("a", "where", reply));
        let record = w.reply(reply);
        assert_eq!(values(&ask(&w, 8, text)), ["Pine"]);
        match action {
            "taint" => {
                w.events(vec![HookEvent::TurnFlagged(Flag {
                    session: session("a"),
                    record,
                })]);
            }
            "withdraw" => w.act(&record, ActKind::Withdraw).unwrap(),
            _ => w.erase(&record),
        }
        let rebuilt = ask(&w, 8, text);
        assert!(rebuilt.ranges().is_empty());
        assert!(rebuilt.widen(&[]).is_empty());
    }
}
