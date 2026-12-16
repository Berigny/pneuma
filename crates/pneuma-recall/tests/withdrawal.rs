//! Recall of a withdrawn record (E08-T08; design 6, "Withdrawal and
//! erasure"; contract reading 19), on the state contract's scripted session
//! H61-withdrawn-turn: U of s0 and A of s1 quoting U, then the person's
//! withdrawal of U, its restore and its withdrawal again. At every seq the
//! log is folded and indexed afresh, as a server started on the vault would
//! read it. The texts are made up here; a stub verifier stands in for the
//! vault.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions.
#![allow(clippy::unwrap_used)]

mod common;

use common::session_log;
use pneuma_decide::AbstainReason;
use pneuma_match::Form;
use pneuma_profile::{Content, Data, Kind, MemFactLog, RecordId, Seq, Timestamp};
use pneuma_recall::{
    recall, Answered, Caller, ExactIndex, MemTexts, Query, RecallError, Reply, Verifier,
};
use pneuma_state::State;
use pneuma_vault::Key;

/// 2026-12-05T00:00:00Z, the first instant of period 5198.
const T0: i64 = 1_796_428_800;

/// A verifier that passes every record.
struct Passes;

impl Verifier for Passes {
    fn verified(&self, _: &RecordId) -> Result<bool, RecallError> {
        Ok(true)
    }
}

/// A caller in the session's scope, which its turns carry.
fn caller(s: &Session) -> Caller {
    let u = s.log.items().iter().find(|i| i.id == s.u).unwrap();
    let scope = u.record.data.get("scope").and_then(Data::as_text).unwrap();
    Caller {
        client: "claude-code".into(),
        scope: scope.into(),
        session: "7b7507c419c586a5dc06ada9c36aa1d9".into(),
    }
}

fn now() -> Timestamp {
    Timestamp {
        secs: T0 + 60,
        nanos: 0,
    }
}

/// The session's log, U and A, each given words of its own, and the
/// person's three acts by seq with their kinds.
struct Session {
    log: MemFactLog,
    texts: MemTexts,
    u: RecordId,
    a: RecordId,
    acts: Vec<(Seq, String)>,
}

fn session() -> Session {
    let log = session_log("H61-withdrawn-turn");
    let shipped = pneuma_decide::shipped().unwrap();
    let state = State::as_of(&log, Seq(u64::MAX), shipped).unwrap();
    let turns: Vec<RecordId> = state
        .records()
        .iter()
        .map(|v| RecordId::parse(&v.record).unwrap())
        .collect();
    let [u, a] = <[RecordId; 2]>::try_from(turns).unwrap();
    let mut texts = MemTexts::new();
    texts.insert(
        u.clone(),
        vec![(Form::Text, "the lighthouse logbook".to_string())],
    );
    texts.insert(
        a.clone(),
        vec![(Form::Text, "the harbour logbook".to_string())],
    );
    let acts = log
        .items()
        .iter()
        .filter(|i| i.record.kind == Kind::Act)
        .map(|i| {
            assert_eq!(i.record.subject.key, u.as_str(), "each act names U");
            let Content::Inline(d) = &i.record.content else {
                panic!("an act is inline");
            };
            let act = d.get("act").and_then(Data::as_text).unwrap();
            (i.seq, act.to_string())
        })
        .collect();
    Session {
        log,
        texts,
        u,
        a,
        acts,
    }
}

/// The state and index as of `at`, read afresh from the log.
fn read(s: &Session, at: Seq) -> (State, ExactIndex) {
    let shipped = pneuma_decide::shipped().unwrap();
    let state = State::as_of(&s.log, at, shipped).unwrap();
    let key = Key::new(&[9; 32]).unwrap();
    let ix = ExactIndex::rebuild(&s.log, at, &s.texts, &key).unwrap();
    assert_eq!(ix.seq(), state.head());
    (state, ix)
}

fn ask(s: &Session, state: &State, ix: &ExactIndex, words: &str) -> Answered {
    match recall(ix, state, &Passes, &Query::new(words), &caller(s), now()).unwrap() {
        Reply::Answered(a) => *a,
        Reply::Refused(why) => panic!("refused: {why:?}"),
    }
}

/// What recall serves: the hits, the records checked, the abstain reason
/// and `why_not`.
type Served = (
    Vec<RecordId>,
    Vec<RecordId>,
    Option<AbstainReason>,
    Vec<&'static str>,
);

fn served(a: &Answered) -> Served {
    (
        a.answer.hits.iter().map(|h| h.record.clone()).collect(),
        a.answer.checked.clone(),
        a.answer.abstain,
        a.answer.why_not.clone(),
    )
}

/// After each act, from the next read: once U is withdrawn, a query of its
/// words alone abstains `no-match` and says `withdrawn`, and a query that
/// reaches U and A returns A alone, never checking U; once restored, U is
/// served again as before the first withdrawal.
#[test]
fn recall_skips_a_withdrawn_record_from_the_next_read_and_serves_it_again_once_restored() {
    let s = session();
    let kinds: Vec<&str> = s.acts.iter().map(|(_, k)| k.as_str()).collect();
    assert_eq!(kinds, ["withdraw", "restore", "withdraw"]);
    let before = Seq(s.acts[0].0 .0 - 1);
    let (state, ix) = read(&s, before);
    assert!(!state.record(&s.u).unwrap().withdrawn);
    let live_alone = served(&ask(&s, &state, &ix, "lighthouse"));
    let live_both = served(&ask(&s, &state, &ix, "logbook"));
    assert_eq!(
        live_alone,
        (vec![s.u.clone()], vec![s.u.clone()], None, vec![])
    );
    assert_eq!(live_both.0.len(), 2);
    assert!(live_both.0.contains(&s.u) && live_both.0.contains(&s.a));
    for (seq, kind) in &s.acts {
        let (state, ix) = read(&s, *seq);
        let withdrawn = kind == "withdraw";
        assert_eq!(state.record(&s.u).unwrap().withdrawn, withdrawn);
        assert!(!state.record(&s.a).unwrap().withdrawn);
        let alone = served(&ask(&s, &state, &ix, "lighthouse"));
        let both = served(&ask(&s, &state, &ix, "logbook"));
        if withdrawn {
            assert_eq!(
                alone,
                (
                    vec![],
                    vec![],
                    Some(AbstainReason::NoMatch),
                    vec!["no-match", "withdrawn"]
                )
            );
            assert_eq!(
                both,
                (
                    vec![s.a.clone()],
                    vec![s.a.clone()],
                    None,
                    vec!["withdrawn"]
                )
            );
        } else {
            assert_eq!(alone, live_alone);
            assert_eq!(both, live_both);
        }
    }
}

/// A withdrawal changes what is served, not what was written: at each act,
/// U's and A's views are as before the first act in every field but
/// `withdrawn`.
#[test]
fn a_withdrawal_leaves_every_grade_and_count_as_it_was() {
    let s = session();
    let first = s.acts[0].0;
    let (before, _) = read(&s, Seq(first.0 - 1));
    let written = |st: &State, r: &RecordId| {
        let mut v = st.record(r).unwrap().clone();
        v.withdrawn = false;
        format!("{v:?}")
    };
    for (seq, _) in &s.acts {
        let (state, _) = read(&s, *seq);
        for r in [&s.u, &s.a] {
            assert_eq!(written(&state, r), written(&before, r));
        }
    }
}

/// Replay: folding the log item by item serves what a fold of the whole
/// log at once serves, at the end and after each act.
#[test]
fn replay_of_the_log_serves_the_same() {
    let s = session();
    let shipped = pneuma_decide::shipped().unwrap();
    let mut step = State::new(shipped);
    let key = Key::new(&[9; 32]).unwrap();
    for item in s.log.items() {
        step.apply(item).unwrap();
        if !s.acts.iter().any(|(seq, _)| *seq == item.seq)
            && item.seq != s.log.items().last().unwrap().seq
        {
            continue;
        }
        let (whole, ix) = read(&s, item.seq);
        let stepped_ix = ExactIndex::rebuild(&s.log, item.seq, &s.texts, &key).unwrap();
        assert_eq!(step.records(), whole.records());
        for words in ["lighthouse", "logbook"] {
            assert_eq!(
                served(&ask(&s, &step, &stepped_ix, words)),
                served(&ask(&s, &whole, &ix, words))
            );
        }
    }
}
