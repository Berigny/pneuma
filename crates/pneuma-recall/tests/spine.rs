//! Spine checks 7 to 9 (foundation 6.1) through `recall`, on the state
//! contract's scripted spine log (H1-spine): A at seq 3 (Thin 60), B at
//! seq 9 (Established 120, also b6) and C at seq 15 (Thin 48), each placed
//! in b1 and written in period 5198. The texts are made up here; a stub
//! verifier stands in for the vault, whose own check `parts.rs` runs. The
//! spine test of F4.7 (E07-T08) asks the same through the tool.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeSet;

use common::session_log;
use pneuma_decide::AbstainReason;
use pneuma_match::Form;
use pneuma_profile::{seal, RecordId, Seq, Timestamp};
use pneuma_recall::{
    recall, Answered, Caller, ExactIndex, MemTexts, Query, RecallError, Refusal, Reply, Verifier,
};
use pneuma_state::State;
use pneuma_vault::Key;

/// 2026-12-05T00:00:00Z, the first instant of period 5198.
const T0: i64 = 1_796_428_800;
/// A period's length in seconds.
const PERIOD: i64 = 345_600;

const A: &str = "sha256:f6bc6513e5cd80342b8c7f35d80a6b0c2c23dff823aef8c9bc1fec659aa801fd";

/// A verifier that fails the records named and passes every other.
struct Fails(BTreeSet<String>);

impl Verifier for Fails {
    fn verified(&self, record: &RecordId) -> Result<bool, RecallError> {
        Ok(!self.0.contains(record.as_str()))
    }
}

fn passes() -> Fails {
    Fails(BTreeSet::new())
}

struct Spine {
    state: State,
    ix: ExactIndex,
    a: RecordId,
    b: RecordId,
    c: RecordId,
}

/// The spine log folded and indexed, each turn given a word of its own.
fn spine() -> Spine {
    let log = session_log("H1-spine");
    let shipped = pneuma_decide::shipped().unwrap();
    let state = State::as_of(&log, Seq(u64::MAX), shipped).unwrap();
    let turns: Vec<RecordId> = state
        .records()
        .iter()
        .map(|v| RecordId::parse(&v.record).unwrap())
        .collect();
    let [a, b, c] = <[RecordId; 3]>::try_from(turns).unwrap();
    assert_eq!(a.as_str(), A);
    let mut texts = MemTexts::new();
    for (r, words) in [
        (&a, "alpha opens the session answer"),
        (&b, "bravo runs a tool for the answer"),
        (&c, "charlie closes the answer"),
    ] {
        texts.insert(r.clone(), vec![(Form::Text, words.to_string())]);
    }
    let key = Key::new(&[9; 32]).unwrap();
    let ix = ExactIndex::rebuild(&log, Seq(u64::MAX), &texts, &key).unwrap();
    assert_eq!(ix.seq(), state.head());
    Spine { state, ix, a, b, c }
}

fn caller() -> Caller {
    Caller {
        client: "claude-code".into(),
        scope: "fcec1af98b54a6067d64de15f93a8566".into(),
        session: "7b7507c419c586a5dc06ada9c36aa1d9".into(),
    }
}

/// An instant in period 5198 + `later`.
fn at(later: i64) -> Timestamp {
    Timestamp {
        secs: T0 + later * PERIOD + 60,
        nanos: 0,
    }
}

fn ask(s: &Spine, v: &dyn Verifier, q: &Query, later: i64) -> Reply {
    recall(&s.ix, &s.state, v, q, &caller(), at(later)).unwrap()
}

fn answered(r: Reply) -> Answered {
    match r {
        Reply::Answered(a) => *a,
        Reply::Refused(why) => panic!("refused: {why:?}"),
    }
}

fn hits(a: &Answered) -> Vec<&RecordId> {
    a.answer.hits.iter().map(|h| &h.record).collect()
}

/// The use fact's sealed bytes, as the vault would write them.
fn use_bytes(a: &Answered) -> String {
    let (rid, bytes) = seal(&a.use_fact.record).unwrap();
    assert_eq!(rid, a.use_fact.id);
    String::from_utf8(bytes).unwrap()
}

#[test]
fn check_7_a_word_only_in_b_returns_b_with_its_place_and_grade() {
    let s = spine();
    let a = answered(ask(&s, &passes(), &Query::new("Bravo"), 0));
    assert_eq!(hits(&a), [&s.b]);
    assert_eq!(
        a.answer.hits[0].why_text(),
        "under b1; terms 1 of 1; grade established; score 120"
    );
    assert_eq!(a.answer.abstain, None);
    assert_eq!(a.answer.checked, std::slice::from_ref(&s.b));
    let bytes = use_bytes(&a);
    assert!(bytes.contains(s.b.as_str()));
    assert!(!bytes.to_lowercase().contains("bravo"));
}

#[test]
fn check_7_an_unknown_word_abstains_and_leaves_the_index_byte_identical() {
    let s = spine();
    let before = s.ix.bytes();
    let a = answered(ask(&s, &passes(), &Query::new("zulu"), 0));
    assert_eq!(s.ix.bytes(), before);
    assert!(a.answer.hits.is_empty());
    assert_eq!(a.answer.abstain, Some(AbstainReason::UnknownTerms));
    assert_eq!(a.answer.unknown, 1);
    assert!(!use_bytes(&a).contains("zulu"));
    // An unknown word beside a known one: B is returned, the unknown one
    // reported.
    let a = answered(ask(&s, &passes(), &Query::new("zulu bravo"), 0));
    assert_eq!(hits(&a), [&s.b]);
    assert_eq!(a.answer.unknown, 1);
    assert_eq!(s.ix.bytes(), before);
}

#[test]
fn check_7_a_place_at_the_core_abstains_unknown_place_with_no_hit() {
    let s = spine();
    let q = Query {
        place: Some("b0".into()),
        ..Query::new("bravo")
    };
    let a = answered(ask(&s, &passes(), &q, 0));
    assert!(a.answer.hits.is_empty());
    assert_eq!(a.answer.abstain, Some(AbstainReason::UnknownPlace));
    assert!(a.answer.checked.is_empty());
    assert_eq!(a.answer.why_not, ["unknown-place", "no-match"]);
    // Through `includes` as well; and a place known to the spine.
    let q = Query {
        includes: Some("b0".into()),
        ..Query::new("bravo")
    };
    let a = answered(ask(&s, &passes(), &q, 0));
    assert_eq!(a.answer.abstain, Some(AbstainReason::UnknownPlace));
    let q = Query {
        place: Some("b1".into()),
        includes: Some("b6".into()),
        ..Query::new("answer")
    };
    assert_eq!(hits(&answered(ask(&s, &passes(), &q, 0))), [&s.b]);
}

#[test]
fn check_7_cites_17_is_refused_with_cites_above_16() {
    let s = spine();
    let q = Query {
        cites: Some("17".into()),
        ..Query::new("bravo")
    };
    assert_eq!(
        ask(&s, &passes(), &q, 0),
        Reply::Refused(vec![Refusal::CitesAbove16])
    );
    let q = Query {
        cites: Some("16".into()),
        ..Query::new("bravo")
    };
    let a = answered(ask(&s, &passes(), &q, 0));
    assert_eq!(a.answer.abstain, Some(AbstainReason::NoMatch));
    // The spine's turns cite nothing: "cites at least 0" keeps B, "at
    // least 1" leaves it out, whatever other items B holds.
    for (k, hit) in [("0", true), ("1", false)] {
        let q = Query {
            cites: Some(k.into()),
            ..Query::new("bravo")
        };
        let a = answered(ask(&s, &passes(), &q, 0));
        assert_eq!(a.answer.hits.len() == 1, hit, "cites {k}");
    }
}

#[test]
fn check_7_use_facts_name_ids_and_never_the_query_words() {
    let s = spine();
    for text in ["bravo", "alpha charlie", "zulu", "answer"] {
        let a = answered(ask(&s, &passes(), &Query::new(text), 0));
        let bytes = use_bytes(&a).to_lowercase();
        for word in text.split(' ') {
            assert!(!bytes.contains(word), "{text}");
        }
        for h in &a.answer.hits {
            assert!(bytes.contains(h.record.as_str()));
        }
    }
}

#[test]
fn check_8_in_period_5199_a_and_c_roll_off_and_b_is_returned() {
    let s = spine();
    for (word, r) in [("alpha", &s.a), ("charlie", &s.c)] {
        let a = answered(ask(&s, &passes(), &Query::new(word), 0));
        assert_eq!(hits(&a), [r], "{word} in 5198");
        let a = answered(ask(&s, &passes(), &Query::new(word), 1));
        assert!(a.answer.hits.is_empty(), "{word}");
        assert_eq!(a.answer.abstain, Some(AbstainReason::NoMatch));
        assert!(a.answer.why_not.contains(&"rolled-off"), "{word}");
    }
    let a = answered(ask(&s, &passes(), &Query::new("bravo"), 1));
    assert_eq!(hits(&a), [&s.b]);
    let a = answered(ask(&s, &passes(), &Query::new("answer"), 1));
    assert_eq!(hits(&a), [&s.b]);
    assert_eq!(a.answer.why_not, ["rolled-off"]);
}

#[test]
fn check_9_b_failing_its_check_abstains_none_verified() {
    let s = spine();
    let fails = Fails([s.b.as_str().to_string()].into());
    let a = answered(ask(&s, &fails, &Query::new("bravo"), 0));
    assert!(a.answer.hits.is_empty());
    assert_eq!(a.answer.abstain, Some(AbstainReason::NoneVerified));
    assert_eq!(a.answer.checked, std::slice::from_ref(&s.b));
    for (word, r) in [("alpha", &s.a), ("charlie", &s.c)] {
        let a = answered(ask(&s, &fails, &Query::new(word), 0));
        assert_eq!(hits(&a), [r], "{word}");
    }
    // B first by tier, failing; A and C after it, by id.
    let a = answered(ask(&s, &fails, &Query::new("answer"), 0));
    let mut ac = [&s.a, &s.c];
    ac.sort_by_key(|r| r.as_str());
    assert_eq!(hits(&a), ac);
    assert_eq!(a.answer.checked[0], s.b);
}

#[test]
fn the_order_is_tier_then_id_and_the_limit_stops_the_checks() {
    let s = spine();
    let q = Query {
        limit: 1,
        ..Query::new("answer")
    };
    let a = answered(ask(&s, &passes(), &q, 0));
    assert_eq!(hits(&a), [&s.b]);
    assert_eq!(a.answer.checked, std::slice::from_ref(&s.b));
    let a = answered(ask(&s, &passes(), &Query::new("answer"), 0));
    let mut ac = vec![&s.a, &s.c];
    ac.sort_by_key(|r| r.as_str());
    ac.insert(0, &s.b);
    assert_eq!(hits(&a), ac);
}

#[test]
fn a_caller_out_of_form_and_an_index_out_of_step_are_errors() {
    let s = spine();
    let bad = Caller {
        client: "vim".into(),
        ..caller()
    };
    let q = Query::new("bravo");
    assert_eq!(
        recall(&s.ix, &s.state, &passes(), &q, &bad, at(0)),
        Err(RecallError::BadCaller)
    );
    for bad in [
        Caller {
            scope: "F".repeat(32),
            ..caller()
        },
        Caller {
            session: "0".repeat(31),
            ..caller()
        },
    ] {
        assert_eq!(
            recall(&s.ix, &s.state, &passes(), &q, &bad, at(0)).map(|_| ()),
            Err(RecallError::BadCaller)
        );
    }
    let log = session_log("H1-spine");
    let shipped = pneuma_decide::shipped().unwrap();
    let earlier = State::as_of(&log, Seq(15), shipped).unwrap();
    assert_eq!(
        recall(&s.ix, &earlier, &passes(), &q, &caller(), at(0)),
        Err(RecallError::NotInStep)
    );
    // Another client of the same project sees nothing of claude-code's.
    let other = Caller {
        client: "cursor".into(),
        ..caller()
    };
    let a = answered(recall(&s.ix, &s.state, &passes(), &q, &other, at(0)).unwrap());
    assert_eq!(a.answer.abstain, Some(AbstainReason::UnknownTerms));
}
