//! E52-T06's cases (RULE-52-06): each chat is written through the capturer
//! into a vault in a throwaway folder and folded from the log, the shipped
//! recall runs over the shipped exact index, and the bridge runs beside it
//! with the integer test model of E09-T01.
//!
//! The test model knows nothing of meaning. It counts a text's words in 64
//! buckets by SHA-256, so two texts with no word in common are alike to it
//! only where their words fall in the same buckets. The names below were
//! chosen so that they do. Every word is made up.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions.
#![allow(clippy::unwrap_used)]

mod harness;

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use pneuma_capture::{ActKind, Flag, HookEvent, Paste};
use pneuma_decide::AbstainReason;
use pneuma_grade::Grade;
use pneuma_lasting_facts::bridge::{
    bridge_recall, confirm, propose, Asked, Bridged, Checked, Confirmed, Current, Held, Proposal,
    Proposed, Reads, Reason, RefusedProposal, Settings, LABEL, LIMIT, NOTICE, PUT,
};
use pneuma_lasting_facts::derived::{
    Accepted, Citation, Fact, Proposer, Refused, Span, Why, PREDICATES,
};
use pneuma_lasting_facts::prompt_pairs::PromptIndex;
use pneuma_profile::{FactLog, RecordId, Seq, Timestamp};
use pneuma_recall::{
    recall, terms, Answer, Caller, ExactIndex, Query, RecallError, Refusal, Reply, Verifier,
};
use pneuma_similar::{
    bucket, words, Entry, Hundredths, ModelError, ModelVersion, Notice, SimilarityModel, TestModel,
};
use pneuma_state::State;
use pneuma_vault::content_hash;

use harness::*;

/// The question. No record below holds any of its words.
const ASKS: &str = "where has she settled";
/// What it is a paraphrase of. The test model puts `Larch` with `she`,
/// `lives` with `where`, `in` with `settled` and `Weir` with `has`.
const HOME: &str = "Larch lives in Weir.";
/// The same of someone else: three quarters as near, since `Wren` shares
/// no bucket with the question.
const NEAR: &str = "Wren lives in Weir.";
/// Half as near: only `lives` and `in` fall with the question's words.
const HALF: &str = "Wren lives in Cove.";
/// As near as [`HALF`], to the hundredth.
const TIED: &str = "Finch lives in Elm.";
/// Nothing like the question to the test model.
const AWAY: &str = "Robin visits Élan.";

/// The integer test model of E09-T01, as it is.
const MODEL: TestModel = TestModel::new();

/// The test model, counting the texts it is asked about.
struct Counting(Cell<usize>);

impl SimilarityModel for Counting {
    fn version(&self) -> ModelVersion {
        MODEL.version()
    }

    fn vector(&self, text: &str) -> Result<Entry, ModelError> {
        self.0.set(self.0.get() + 1);
        MODEL.vector(text)
    }
}

/// The stand-in for E52-T03: it says a value is not current when the test
/// names it, and keeps what it was asked.
#[derive(Default)]
struct Says {
    not: BTreeMap<&'static str, &'static str>,
    asked: RefCell<Vec<(String, Seq, Timestamp)>>,
}

impl Says {
    fn not(values: &[(&'static str, &'static str)]) -> Says {
        Says {
            not: values.iter().copied().collect(),
            asked: RefCell::default(),
        }
    }

    /// The values it was asked about, in order.
    fn values(&self) -> Vec<String> {
        self.asked.borrow().iter().map(|a| a.0.clone()).collect()
    }
}

impl Current for Says {
    fn value(&self, fact: &Accepted, now: Timestamp) -> Result<Held, RecallError> {
        let value = fact.fact.value.clone();
        let held = self.not.get(value.as_str()).copied();
        self.asked.borrow_mut().push((value, fact.read, now));
        Ok(held.map_or(Held::Current, Held::Not))
    }
}

/// The caller's clock, `later` periods after the chats.
fn now(later: i64) -> Timestamp {
    Timestamp {
        secs: T0 + later * PERIOD + 3_600,
        nanos: 0,
    }
}

fn hundredths(n: u8) -> Hundredths {
    Hundredths::new(n).unwrap()
}

fn set<'a>(
    model: &'a dyn SimilarityModel,
    floor: u8,
    limit: u8,
    current: &'a dyn Current,
) -> Settings<'a> {
    Settings {
        model,
        floor: hundredths(floor),
        limit,
        list: &PREDICATES,
        current,
    }
}

/// A call of the bridge, with everything a test may vary.
fn run(
    w: &World,
    verify: &dyn Verifier,
    q: &Query,
    who: &Caller,
    later: i64,
    with: &Settings<'_>,
) -> Result<Bridged, Vec<Refusal>> {
    let texts = Texts(w.vault());
    let from = Reads {
        ix: &w.ix,
        state: &w.state,
        texts: &texts,
        verify,
    };
    bridge_recall(&from, q, who, now(later), with).unwrap()
}

/// The bridge with the test model, a floor of 30 hundredths, the full
/// limit and a stand-in that calls every value current.
fn ask_at(w: &World, asks: &str, later: i64) -> Bridged {
    let says = Says::default();
    let with = set(&MODEL, 30, LIMIT, &says);
    run(w, w.vault(), &Query::new(asks), &caller(HERE), later, &with).unwrap()
}

fn ask(w: &World, asks: &str) -> Bridged {
    ask_at(w, asks, 0)
}

/// The shipped recall's own answer to the same query.
fn shipped(w: &World, q: &Query, later: i64) -> Answer {
    match recall(&w.ix, &w.state, w.vault(), q, &caller(HERE), now(later)).unwrap() {
        Reply::Answered(a) => a.answer,
        Reply::Refused(why) => panic!("refused: {why:?}"),
    }
}

/// What similarity proposes for the question, read on its own.
fn proposed(w: &World, q: &Query, later: i64, with: &Settings<'_>) -> Proposed {
    let texts = Texts(w.vault());
    let from = Reads {
        ix: &w.ix,
        state: &w.state,
        texts: &texts,
        verify: w.vault(),
    };
    let asked = Asked::of(q, &caller(HERE), now(later));
    propose(&from, &q.text, &asked, with).unwrap()
}

/// Proposals put to the check on their own, whoever made them.
fn checked(
    w: &World,
    verify: &dyn Verifier,
    q: &Query,
    later: i64,
    proposals: &[Proposal],
    with: &Settings<'_>,
) -> Checked {
    let texts = Texts(w.vault());
    let from = Reads {
        ix: &w.ix,
        state: &w.state,
        texts: &texts,
        verify,
    };
    let asked = Asked::of(q, &caller(HERE), now(later));
    confirm(&from, &asked, proposals, with).unwrap()
}

/// The span of `words` in `text`, at their first place.
fn span(text: &str, words: &str) -> Span {
    let start = text.find(words).unwrap();
    Span::of(text, start..start + words.len()).unwrap()
}

/// A fact made by hand, as a model might propose one: that `subject` lives
/// in `value`, resting on `record`, whose words are `text`, at `statement`.
fn lives(record: &RecordId, text: &str, statement: &str, subject: &str, value: &str) -> Fact {
    Fact {
        predicates: PREDICATES.version.to_string(),
        subject: subject.to_string(),
        predicate: "lives-in".to_string(),
        value: value.to_string(),
        rests_on: vec![Citation {
            record: record.clone(),
            part: 0,
            statement: span(text, statement),
            subject: span(text, subject),
            value: span(text, value),
        }],
    }
}

/// The fact a reply of exactly `subject lives in value.` holds.
fn home(w: &World, subject: &str, value: &str) -> Fact {
    let text = format!("{subject} lives in {value}.");
    lives(&w.reply(&text), &text, &text, subject, value)
}

fn at(fact: Fact, score: u8) -> Proposal {
    Proposal {
        fact,
        score: hundredths(score),
    }
}

/// What each returned fact says, with its score.
fn said(facts: &[Confirmed]) -> BTreeSet<(String, String, u8)> {
    facts
        .iter()
        .map(|c| {
            let f = &c.accepted.fact;
            (f.subject.clone(), f.value.clone(), c.score.get())
        })
        .collect()
}

fn these(facts: &[(&str, &str, u8)]) -> BTreeSet<(String, String, u8)> {
    facts
        .iter()
        .map(|(s, v, n)| (s.to_string(), v.to_string(), *n))
        .collect()
}

/// A refusal by E52-T02's check, about the whole of one cited record.
fn by_check(source: usize, why: Why) -> Reason {
    Reason::Check(Refused {
        source: Some(source),
        span: None,
        why,
    })
}

/// A world of chats, each one reply in its own chat.
fn world(replies: &[&str]) -> World {
    let mut w = World::new();
    for (n, reply) in replies.iter().enumerate() {
        w.events(chat(&format!("chat-{n}"), "tell me", reply));
    }
    w
}

/// The fold and both indexes rebuilt from the log alone.
fn replay(w: &mut World) {
    w.ix = ExactIndex::new(w.vault().term_key());
    w.prompts = PromptIndex::new(w.vault().term_key());
    w.state = State::new(pneuma_decide::shipped().unwrap());
    w.catch_up();
}

fn flag(w: &mut World, chat: &str, record: &RecordId) {
    w.events(vec![HookEvent::TurnFlagged(Flag {
        session: session(chat),
        record: record.clone(),
    })]);
}

/// The buckets the test model puts a text's words in, in order.
fn buckets(text: &str) -> Vec<usize> {
    let mut out: Vec<usize> = words(text).iter().map(|w| bucket(w)).collect();
    out.sort_unstable();
    out
}

#[test]
fn a_paraphrase_with_no_shared_words_reaches_a_fact_exact_recall_cannot() {
    let w = world(&[HOME, AWAY]);
    // The question and the statement share no word: not as recall's terms,
    // which fold case, and not as the test model's words, which do not.
    let asked: BTreeSet<String> = terms(ASKS).into_iter().collect();
    assert!(terms(HOME).iter().all(|t| !asked.contains(t)));
    assert!(words(HOME).iter().all(|t| !words(ASKS).contains(t)));
    // So the shipped recall finds nothing and abstains.
    let exact = shipped(&w, &Query::new(ASKS), 0);
    assert!(exact.hits.is_empty());
    assert_eq!(exact.abstain, Some(AbstainReason::UnknownTerms));
    assert_eq!(exact.unknown, 4);
    // What relates them is the test model's buckets alone.
    assert_eq!(buckets(ASKS), buckets(HOME));
    let b = ask(&w, ASKS);
    // The shipped answer is as it was: no hit is added and it still
    // abstains for the same reason.
    assert_eq!(b.recalled, exact);
    // The fact comes in a list apart, as a derived fact with its spans.
    let ran = b.bridge.as_ref().unwrap();
    let [c] = b.facts() else {
        panic!("one fact: {b:?}")
    };
    assert_eq!(c.accepted.fact, home(&w, "Larch", "Weir"));
    assert_eq!(c.accepted.fact.predicate, "lives-in");
    assert_eq!(c.accepted.by, Proposer::Model);
    assert_eq!(c.accepted.grade, Grade::Thin);
    assert_eq!(c.accepted.read, w.state.head());
    assert_eq!(c.score, Hundredths::FULL);
    assert_eq!((c.label(), b.notice()), (LABEL, Some(NOTICE)));
    // Two facts were read; the one nothing like the question was never a
    // proposal.
    assert_eq!((ran.pool, ran.put, ran.left, ran.unread), (2, 1, 0, 0));
    assert!(ran.refused.is_empty() && b.why_not().is_empty());
    assert_eq!((ran.notice, ran.read), (None, w.state.head()));
    // The answer names the model that proposed and the settings in use.
    assert_eq!(ran.model, MODEL.version());
    assert_eq!((ran.floor, ran.limit), (hundredths(30), LIMIT));
}

#[test]
fn the_bridge_does_not_run_when_exact_recall_has_a_hit() {
    let alone = world(&[HOME]);
    let mut with_hit = world(&[HOME]);
    with_hit.events(chat("more", "and", "So she said."));
    let q = Query::new(ASKS);
    let call = |w: &World| {
        let (model, says, checks) = (Counting(Cell::new(0)), Says::default(), w.checks(&[]));
        let with = set(&model, 30, LIMIT, &says);
        let b = run(w, &checks, &q, &caller(HERE), 0, &with).unwrap();
        (b, model.0.get(), says.values(), checks.made.get())
    };
    // With no hit the bridge runs: the model reads the fact and the
    // question, and the fact is checked.
    let (b, read, asked, made) = call(&alone);
    assert_eq!(b.facts().len(), 1);
    assert_eq!((read, asked, made > 0), (2, vec!["Weir".to_string()], true));
    // One of the question's words in a reply is a hit, and then the bridge
    // does nothing at all: the model is not asked, no fact is checked, and
    // the vault is asked only what the shipped recall asks of it.
    let exact = shipped(&with_hit, &q, 0);
    assert_eq!(exact.hits.len(), 1);
    assert_eq!(exact.hits[0].record, with_hit.reply("So she said."));
    let (b, read, asked, made) = call(&with_hit);
    assert_eq!(b.recalled, exact);
    assert_eq!(b.bridge, None);
    assert!(b.facts().is_empty() && b.why_not().is_empty());
    assert_eq!(b.notice(), None);
    assert_eq!((read, asked, made), (0, Vec::new(), exact.checked.len()));
    // The fact was there to propose all the while.
    let says = Says::default();
    let found = proposed(&with_hit, &q, 0, &set(&MODEL, 30, LIMIT, &says));
    assert_eq!(found.proposals, [at(home(&with_hit, "Larch", "Weir"), 100)]);
}

#[test]
fn a_proposal_over_a_tainted_fact_is_refused_however_similar() {
    let mut w = world(&[HOME, HALF]);
    let record = w.reply(HOME);
    flag(&mut w, "chat-0", &record);
    assert!(w.state.record(&record).unwrap().tainted);
    let q = Query::new(ASKS);
    // Similarity proposes it all the same, and first: nothing is nearer.
    let says = Says::default();
    let found = proposed(&w, &q, 0, &set(&MODEL, 30, LIMIT, &says));
    assert_eq!(
        found.proposals,
        [
            at(home(&w, "Larch", "Weir"), 100),
            at(home(&w, "Wren", "Cove"), 50)
        ]
    );
    // The check refuses it, and the lesser, clean fact is the one returned.
    let b = ask(&w, ASKS);
    assert_eq!(said(b.facts()), these(&[("Wren", "Cove", 50)]));
    let refused = RefusedProposal {
        rests_on: vec![record.clone()],
        score: Hundredths::FULL,
        why: vec![by_check(0, Why::Tainted)],
    };
    assert_eq!(
        b.bridge.as_ref().unwrap().refused,
        std::slice::from_ref(&refused)
    );
    assert_eq!(b.why_not(), ["tainted"]);
    // A refused proposal takes no place among the facts: asked for one
    // fact, the clean one still comes.
    let with = set(&MODEL, 30, 1, &says);
    let one = run(&w, w.vault(), &q, &caller(HERE), 0, &with).unwrap();
    assert_eq!(said(one.facts()), these(&[("Wren", "Cove", 50)]));
    assert_eq!(one.bridge.as_ref().unwrap().put, 2);
    // Alone, it leaves nothing, and the answer abstains as the shipped
    // recall does, with the refusal as a reason and no fact.
    let mut w = world(&[HOME]);
    let record = w.reply(HOME);
    flag(&mut w, "chat-0", &record);
    let b = ask(&w, ASKS);
    assert_eq!(b.recalled, shipped(&w, &q, 0));
    assert_eq!(b.recalled.abstain, Some(AbstainReason::UnknownTerms));
    assert!(b.facts().is_empty());
    assert_eq!(b.notice(), None);
    assert_eq!(b.bridge.as_ref().unwrap().refused, [refused]);
    // Rebuilt from the log alone, the answer is the same.
    replay(&mut w);
    assert_eq!(ask(&w, ASKS), b);
}

#[test]
fn a_withdrawn_or_erased_source_supports_no_proposal() {
    let mut w = world(&[HOME]);
    let record = w.reply(HOME);
    let q = Query::new(ASKS);
    let says = Says::default();
    let with = set(&MODEL, 30, LIMIT, &says);
    let before = ask(&w, ASKS);
    assert_eq!(before.facts().len(), 1);
    // What similarity proposed while the record stood.
    let stale = proposed(&w, &q, 0, &with).proposals;
    assert_eq!(stale, [at(home(&w, "Larch", "Weir"), 100)]);
    // Withdrawn, its bytes still verify and still match, and it is still
    // proposed: the person's act is what refuses it.
    w.act(&record, ActKind::Withdraw).unwrap();
    assert_eq!(proposed(&w, &q, 0, &with).proposals, stale);
    let b = ask(&w, ASKS);
    assert!(b.facts().is_empty());
    assert_eq!(b.recalled, shipped(&w, &q, 0));
    let ran = b.bridge.as_ref().unwrap();
    assert_eq!(ran.refused[0].why, [by_check(0, Why::Withdrawn)]);
    assert_eq!(b.why_not(), ["withdrawn"]);
    replay(&mut w);
    assert_eq!(ask(&w, ASKS), b);
    // Restored, the fact comes back as it was.
    w.act(&record, ActKind::Restore).unwrap();
    assert_eq!(said(ask(&w, ASKS).facts()), said(before.facts()));
    // Erased, there is no text left to read, so nothing is proposed.
    w.erase(&record);
    let b = ask(&w, ASKS);
    let ran = b.bridge.as_ref().unwrap();
    assert_eq!((ran.pool, ran.put), (0, 0));
    assert!(b.facts().is_empty() && ran.refused.is_empty());
    assert_eq!(b.recalled, shipped(&w, &q, 0));
    // A proposal made before the erasure is refused after it, at any
    // score.
    let got = checked(&w, w.vault(), &q, 0, &stale, &with);
    assert!(got.facts.is_empty());
    assert_eq!(got.refused[0].why, [by_check(0, Why::Erased)]);
    assert_eq!(got.refused[0].score, Hundredths::FULL);
    replay(&mut w);
    assert_eq!(ask(&w, ASKS), b);
    assert_eq!(checked(&w, w.vault(), &q, 0, &stale, &with), got);
}

#[test]
fn a_proposal_the_rules_refuse_is_not_returned_whatever_its_score() {
    let doubt = "Wren doubts that Larch lives in Weir.";
    let denial = "Larch never lives in Weir.";
    let w = world(&[doubt, denial, HALF]);
    let q = Query::new(ASKS);
    let says = Says::default();
    let with = set(&MODEL, 1, LIMIT, &says);
    // Plain code reads no fact in a doubt or a denial, so similarity has
    // only the one statement to propose, near as the others are.
    let found = proposed(&w, &q, 0, &with);
    assert_eq!(found.pool, 1);
    assert_eq!(found.proposals, [at(home(&w, "Wren", "Cove"), 50)]);
    // A proposer that reads them anyway, as a model might, and gives each
    // the highest score there is.
    let clean = home(&w, "Wren", "Cove");
    let in_doubt = lives(
        &w.reply(doubt),
        doubt,
        "Larch lives in Weir.",
        "Larch",
        "Weir",
    );
    let denied = lives(&w.reply(denial), denial, denial, "Larch", "Weir");
    let mut other_value = clean.clone();
    other_value.value = "Weir".to_string();
    let mut other_subject = clean.clone();
    other_subject.subject = "Larch".to_string();
    let mut other_predicate = clean.clone();
    other_predicate.predicate = "works-at".to_string();
    let mut other_bytes = clean.clone();
    other_bytes.rests_on[0].value.hash = content_hash(b"Weir");
    let proposals = [
        at(in_doubt, 100),
        at(denied, 100),
        at(other_value, 100),
        at(other_subject, 100),
        at(other_predicate, 100),
        at(other_bytes, 100),
        at(clean.clone(), 1),
    ];
    let got = checked(&w, w.vault(), &q, 0, &proposals, &with);
    // Only the fact its record states comes back, least similar of all.
    let [kept] = got.facts.as_slice() else {
        panic!("one fact: {got:?}")
    };
    assert_eq!((&kept.accepted.fact, kept.score.get()), (&clean, 1));
    assert_eq!((got.put, got.left), (7, 0));
    let mut codes: Vec<Vec<&str>> = got
        .refused
        .iter()
        .map(|r| r.why.iter().map(Reason::code).collect())
        .collect();
    codes.sort();
    assert_eq!(
        codes,
        [
            vec!["hash-differs"],
            vec!["not-one-statement"],
            vec!["not-stated"],
            vec!["not-stated"],
            vec!["subject-differs"],
            vec!["value-differs"],
        ]
    );
    assert!(got.refused.iter().all(|r| r.score == Hundredths::FULL));
    // A refused proposal is never put to the question of its value.
    assert_eq!(says.values(), ["Cove"]);
    // With every proposal refused, none survives.
    let none = checked(&w, w.vault(), &q, 0, &proposals[..6], &with);
    assert!(none.facts.is_empty());
    assert_eq!(none.refused.len(), 6);
}

#[test]
fn a_fact_is_returned_only_when_its_value_is_the_current_one() {
    let w = world(&[NEAR, HALF]);
    let q = Query::new(ASKS);
    let both = these(&[("Wren", "Weir", 75), ("Wren", "Cove", 50)]);
    // Called current, both values come back.
    assert_eq!(said(ask(&w, ASKS).facts()), both);
    // Told the nearer one was replaced, the bridge returns the other.
    let replaced = Says::not(&[("Weir", "superseded")]);
    let with = set(&MODEL, 30, LIMIT, &replaced);
    let b = run(&w, w.vault(), &q, &caller(HERE), 0, &with).unwrap();
    assert_eq!(said(b.facts()), these(&[("Wren", "Cove", 50)]));
    let ran = b.bridge.as_ref().unwrap();
    assert_eq!(
        ran.refused,
        [RefusedProposal {
            rests_on: vec![w.reply(NEAR)],
            score: hundredths(75),
            why: vec![Reason::NotCurrent("superseded")],
        }]
    );
    assert_eq!(b.why_not(), ["not-current"]);
    // It is asked about each fact that stands, at the position the fact
    // was checked at and the caller's clock.
    assert_eq!(
        *replaced.asked.borrow(),
        [
            ("Weir".to_string(), w.state.head(), now(0)),
            ("Cove".to_string(), w.state.head(), now(0)),
        ]
    );
    // With no value current, none survives and the answer abstains as the
    // shipped recall does.
    let undecided =
        |_: &Accepted, _: Timestamp| -> Result<Held, RecallError> { Ok(Held::Not("undecided")) };
    let with = set(&MODEL, 30, LIMIT, &undecided);
    let b = run(&w, w.vault(), &q, &caller(HERE), 0, &with).unwrap();
    assert!(b.facts().is_empty());
    assert_eq!(b.notice(), None);
    assert_eq!(b.recalled, shipped(&w, &q, 0));
    let ran = b.bridge.as_ref().unwrap();
    assert_eq!((ran.put, ran.refused.len()), (2, 2));
    assert_eq!(b.why_not(), ["not-current"]);
    assert!(ran
        .refused
        .iter()
        .all(|r| r.why == [Reason::NotCurrent("undecided")]));
}

/// Seven statements, each less like the question than the one before.
const LADDER: [(&str, &str, u8); 7] = [
    ("Larch", "Weir", 100),
    ("Wren", "Weir", 75),
    ("Wren", "Cove", 50),
    ("Robin", "Elm Cove", 44),
    ("Plover", "Tarn Fell Glen", 40),
    ("Heron", "Brae Firth Holt Ness", 37),
    ("Teal", "Pell Varn Oster Brack Sedge", 35),
];

fn ladder() -> World {
    let replies: Vec<String> = LADDER
        .iter()
        .map(|(s, v, _)| format!("{s} lives in {v}."))
        .collect();
    let replies: Vec<&str> = replies.iter().map(String::as_str).collect();
    world(&replies)
}

#[test]
fn the_floor_and_the_limit_bound_what_is_put_to_the_check() {
    let mut w = ladder();
    w.events(chat("away", "tell me", AWAY));
    let q = Query::new(ASKS);
    let call = |floor: u8, limit: u8| {
        let says = Says::default();
        let with = set(&MODEL, floor, limit, &says);
        let b = run(&w, w.vault(), &q, &caller(HERE), 0, &with).unwrap();
        (b, says.values().len())
    };
    // Similarity lists all seven, nearest first, and not the eighth, which
    // is nothing like the question.
    let says = Says::default();
    let found = proposed(&w, &q, 0, &set(&MODEL, 30, LIMIT, &says));
    assert_eq!(found.pool, 8);
    let listed: Vec<Proposal> = LADDER
        .iter()
        .map(|(s, v, n)| at(home(&w, s, v), *n))
        .collect();
    assert_eq!(found.proposals, listed);
    // Five are put and pass, and the two furthest are never checked.
    let (b, asked) = call(30, LIMIT);
    let ran = b.bridge.as_ref().unwrap();
    assert_eq!(said(b.facts()), these(&LADDER[..5]));
    assert_eq!((ran.pool, ran.put, ran.left, asked), (8, 5, 2, 5));
    // A caller may ask for fewer facts, never for more than five.
    let (more, asked) = call(30, 9);
    assert_eq!((more.bridge.as_ref().unwrap().limit, asked), (LIMIT, 5));
    assert_eq!(more.facts(), b.facts());
    let (two, asked) = call(30, 2);
    assert_eq!(said(two.facts()), these(&LADDER[..2]));
    assert_eq!(asked, 2);
    let (none, asked) = call(30, 0);
    assert!(none.facts().is_empty());
    assert_eq!((none.bridge.as_ref().unwrap().put, asked), (0, 0));
    // A proposal under the floor is not put: at the floor it is.
    assert_eq!(said(call(45, LIMIT).0.facts()), these(&LADDER[..3]));
    assert_eq!(said(call(44, LIMIT).0.facts()), these(&LADDER[..4]));
    assert_eq!(said(call(100, LIMIT).0.facts()), these(&LADDER[..1]));
    // A statement nothing like the question is no proposal at any floor.
    let (b, _) = call(0, LIMIT);
    assert_eq!(b.bridge.as_ref().unwrap().floor, hundredths(1));
    let found = proposed(&w, &q, 0, &set(&MODEL, 0, LIMIT, &says));
    assert_eq!(found.proposals.len(), 7);
    let away = lives_nowhere(&w);
    let got = checked(&w, w.vault(), &q, 0, &[away], &set(&MODEL, 0, LIMIT, &says));
    assert_eq!((got.put, got.left, got.facts.len()), (0, 1, 0));
}

/// A true fact proposed with a score of nothing.
fn lives_nowhere(w: &World) -> Proposal {
    Proposal {
        fact: home(w, "Larch", "Weir"),
        score: Hundredths::ZERO,
    }
}

#[test]
fn a_score_orders_the_check_and_never_the_facts_or_their_grades() {
    let w = world(&[HOME, NEAR, HALF, TIED]);
    let q = Query::new(ASKS);
    let says = Says::default();
    let with = set(&MODEL, 1, LIMIT, &says);
    let facts = [
        home(&w, "Larch", "Weir"),
        home(&w, "Wren", "Weir"),
        home(&w, "Wren", "Cove"),
    ];
    let ids =
        |got: &Checked| -> Vec<String> { got.facts.iter().map(|c| c.accepted.fact.id()).collect() };
    let mut by_id: Vec<String> = facts.iter().map(Fact::id).collect();
    by_id.sort();
    // The same three facts under every assignment of three scores come
    // back in one order, the order of their ids, each as it was accepted.
    let scores = [[90, 50, 10], [10, 50, 90], [50, 90, 10], [10, 90, 50]];
    let mut first: Option<Checked> = None;
    for given in scores {
        let proposals: Vec<Proposal> = facts
            .iter()
            .zip(given)
            .map(|(f, n)| at(f.clone(), n))
            .collect();
        let got = checked(&w, w.vault(), &q, 0, &proposals, &with);
        assert_eq!(ids(&got), by_id);
        for c in &got.facts {
            let given_to = proposals.iter().find(|p| p.fact == c.accepted.fact);
            assert_eq!(Some(c.score), given_to.map(|p| p.score));
            assert_eq!(c.accepted.grade, Grade::Thin);
        }
        let accepted =
            |g: &Checked| -> Vec<Accepted> { g.facts.iter().map(|c| c.accepted.clone()).collect() };
        if let Some(first) = &first {
            assert_eq!(accepted(&got), accepted(first));
        }
        first = Some(got);
    }
    // The order they are put in is the score's: highest first, as what the
    // stand-in was asked shows.
    says.asked.borrow_mut().clear();
    let proposals = [
        at(facts[2].clone(), 20),
        at(facts[0].clone(), 60),
        at(facts[1].clone(), 40),
    ];
    checked(&w, w.vault(), &q, 0, &proposals, &with);
    assert_eq!(says.values(), ["Weir", "Weir", "Cove"]);
    // Two at one score are put in order of their ids, so the one put when
    // one fact is asked for is the same every time.
    let tied = proposed(&w, &q, 0, &with).proposals;
    let pair: Vec<&Proposal> = tied.iter().filter(|p| p.score.get() == 50).collect();
    assert_eq!(pair.len(), 2);
    assert!(pair[0].fact.id() < pair[1].fact.id());
    let one = set(&MODEL, 1, 1, &says);
    let backwards = [pair[1].clone(), pair[0].clone()];
    for given in [[pair[0].clone(), pair[1].clone()], backwards] {
        let got = checked(&w, w.vault(), &q, 0, &given, &one);
        assert_eq!(ids(&got), [pair[0].fact.id()]);
        assert_eq!((got.put, got.left), (1, 1));
    }
    // One fact proposed twice is one proposal, at its higher score.
    let twice = [at(facts[0].clone(), 20), at(facts[0].clone(), 70)];
    for given in [
        [twice[0].clone(), twice[1].clone()],
        [twice[1].clone(), twice[0].clone()],
    ] {
        let got = checked(&w, w.vault(), &q, 0, &given, &with);
        assert_eq!((got.put, got.left, got.facts.len()), (1, 1, 1));
        assert_eq!(got.facts[0].score, hundredths(70));
    }
}

#[test]
fn a_refused_proposal_takes_no_place_and_at_most_twenty_are_put() {
    let w = world(&[HOME, HALF]);
    let q = Query::new(ASKS);
    let says = Says::default();
    let with = set(&MODEL, 1, LIMIT, &says);
    // Proposals that are each wrong in their own way: the cited bytes are
    // not the value they name.
    let wrong = |n: usize| {
        let mut f = home(&w, "Larch", "Weir");
        f.value = format!("Weir{n}");
        at(f, 100)
    };
    let clean = at(home(&w, "Wren", "Cove"), 2);
    // Nineteen refused and the clean one after them: it is the twentieth
    // put, and it passes.
    let mut proposals: Vec<Proposal> = (0..19).map(wrong).collect();
    proposals.push(clean.clone());
    let got = checked(&w, w.vault(), &q, 0, &proposals, &with);
    assert_eq!((got.put, got.left), (usize::from(PUT), 0));
    assert_eq!((got.facts.len(), got.refused.len()), (1, 19));
    assert_eq!(got.facts[0].accepted.fact, clean.fact);
    // One more refusal before it, and the check stops at twenty with the
    // clean fact unread.
    let mut proposals: Vec<Proposal> = (0..20).map(wrong).collect();
    proposals.push(clean);
    let got = checked(&w, w.vault(), &q, 0, &proposals, &with);
    assert_eq!((got.put, got.left), (20, 1));
    assert_eq!((got.facts.len(), got.refused.len()), (0, 20));
    assert!(got
        .refused
        .iter()
        .all(|r| r.why.iter().map(Reason::code).eq(["value-differs"])));
}

#[test]
fn only_the_callers_scope_is_read() {
    let mut w = world(&[HALF]);
    w.events_in(ELSEWHERE, chat("far", "tell me", HOME));
    let far = w.reply(HOME);
    let q = Query::new(ASKS);
    let says = Says::default();
    let with = set(&MODEL, 1, LIMIT, &says);
    // A caller here is proposed only what is here.
    let b = ask(&w, ASKS);
    assert_eq!(b.bridge.as_ref().unwrap().pool, 1);
    assert_eq!(said(b.facts()), these(&[("Wren", "Cove", 50)]));
    // A caller there is proposed what is there.
    let anything = Says::default();
    let there = set(&MODEL, 1, LIMIT, &anything);
    let there = run(&w, w.vault(), &q, &caller(ELSEWHERE), 0, &there).unwrap();
    assert_eq!(said(there.facts()), these(&[("Larch", "Weir", 100)]));
    // A proposal made by hand over the other scope's record is refused for
    // its scope alone, whether or not its bytes are right, and the vault
    // is never asked about the record.
    let right = home(&w, "Larch", "Weir");
    let mut wrong = right.clone();
    wrong.value = "Cove".to_string();
    for fact in [right.clone(), wrong] {
        let checks = w.checks(&[]);
        let got = checked(&w, &checks, &q, 0, &[at(fact, 100)], &with);
        assert!(got.facts.is_empty());
        assert_eq!(got.refused[0].why, [Reason::OutOfScope(0)]);
        assert_eq!(got.refused[0].why[0].code(), "out-of-scope");
        assert_eq!(got.refused[0].rests_on, std::slice::from_ref(&far));
        assert_eq!(checks.made.get(), 0);
    }
    // One source out of scope refuses a fact that also rests on one in it.
    let mut both = home(&w, "Wren", "Cove");
    both.rests_on.push(right.rests_on[0].clone());
    let got = checked(&w, w.vault(), &q, 0, &[at(both, 100)], &with);
    assert_eq!(got.refused[0].why, [Reason::OutOfScope(1)]);
    assert!(says.values().is_empty());
}

#[test]
fn a_source_recall_would_not_serve_supports_no_proposal() {
    // A Thin record is in recall in its own period and rolled off in the
    // next. The fact goes with it.
    let w = world(&[HOME]);
    assert_eq!(ask(&w, ASKS).facts().len(), 1);
    let b = ask_at(&w, ASKS, 1);
    assert!(b.facts().is_empty());
    let ran = b.bridge.as_ref().unwrap();
    assert_eq!(ran.refused[0].why, [Reason::Skipped(0, "rolled-off")]);
    assert_eq!(b.why_not(), ["rolled-off"]);
    assert_eq!(b.recalled, shipped(&w, &Query::new(ASKS), 1));
    // An Established record gives a fact that is still at most Thin, since
    // similarity proposed it.
    let w = World::graded(mid_chat("tell me", HOME));
    let source = w.state.record(&w.reply(HOME)).unwrap();
    assert_eq!(source.graded.grade, Grade::Established);
    let b = ask(&w, ASKS);
    let [c] = b.facts() else {
        panic!("one fact: {b:?}")
    };
    assert_eq!(
        (c.accepted.counted, c.accepted.grade),
        (Grade::Established, Grade::Thin)
    );
    // It is served while its record is, and no longer: the record fades
    // at its third fade tick.
    assert_eq!(ask_at(&w, ASKS, 20).facts().len(), 1);
    let b = ask_at(&w, ASKS, 21);
    assert!(b.facts().is_empty());
    let ran = b.bridge.as_ref().unwrap();
    assert_eq!(ran.refused[0].why, [Reason::Skipped(0, "faded")]);
    // A paste nothing has matched is Collapsed and never in recall.
    let mut w = world(&[AWAY]);
    w.events(vec![HookEvent::PasteReceived(Paste {
        session: session("chat-0"),
        id: b"p1".to_vec(),
        bytes: HOME.as_bytes().to_vec(),
    })]);
    let b = ask(&w, ASKS);
    assert!(b.facts().is_empty());
    let ran = b.bridge.as_ref().unwrap();
    assert_eq!(ran.refused[0].score, Hundredths::FULL);
    assert_eq!(
        ran.refused[0].why,
        [
            Reason::Skipped(0, "collapsed"),
            Reason::Skipped(0, "unmatched-paste")
        ]
    );
    assert_eq!(b.why_not(), ["collapsed", "unmatched-paste"]);
}

#[test]
fn a_record_written_after_the_callers_period_is_not_read() {
    let mut w = world(&[HALF]);
    w.wait(1);
    w.events(chat("late", "tell me", HOME));
    let q = Query::new(ASKS);
    let says = Says::default();
    let with = set(&MODEL, 1, LIMIT, &says);
    // A caller whose clock is still in the first period is proposed only
    // what was written by then.
    let b = ask(&w, ASKS);
    assert_eq!(b.bridge.as_ref().unwrap().pool, 1);
    assert_eq!(said(b.facts()), these(&[("Wren", "Cove", 50)]));
    let late = at(home(&w, "Larch", "Weir"), 100);
    let got = checked(&w, w.vault(), &q, 0, std::slice::from_ref(&late), &with);
    assert!(got.facts.is_empty());
    assert_eq!(got.refused[0].why, [Reason::WrittenLater(0)]);
    assert_eq!(got.refused[0].why[0].code(), "written-later");
    // In the next period it is read, and the older, Thin one has rolled
    // off.
    let got = checked(&w, w.vault(), &q, 1, &[late], &with);
    assert_eq!(got.facts.len(), 1);
    let b = ask_at(&w, ASKS, 1);
    assert_eq!(said(b.facts()), these(&[("Larch", "Weir", 100)]));
    assert_eq!(b.why_not(), ["rolled-off"]);
    // Each record a fact rests on is read so: one fact on an old record
    // and a new one is refused for the old, wherever it is cited.
    let old = "Wren lives in Cove. So it goes.";
    let mut w = world(&[old]);
    w.wait(1);
    w.events(chat("late", "tell me", HALF));
    let mut both = lives(&w.reply(old), old, HALF, "Wren", "Cove");
    both.rests_on
        .push(home(&w, "Wren", "Cove").rests_on[0].clone());
    let mut turned = both.clone();
    turned.rests_on.reverse();
    for (fact, place) in [(both, 0), (turned.clone(), 1)] {
        let got = checked(&w, w.vault(), &q, 1, &[at(fact.clone(), 100)], &with);
        assert_eq!(got.refused[0].why, [Reason::Skipped(place, "rolled-off")]);
        let early = checked(&w, w.vault(), &q, 0, &[at(fact, 100)], &with);
        assert_eq!(early.refused[0].why, [Reason::WrittenLater(1 - place)]);
    }
    // And every reason is given: a record written later does not hide
    // what refuses the one cited after it.
    let mut cites = Query::new(ASKS);
    cites.cites = Some("1".to_string());
    let got = checked(&w, w.vault(), &cites, 0, &[at(turned, 100)], &with);
    assert_eq!(
        got.refused[0].why,
        [Reason::WrittenLater(0), Reason::Filtered(1)]
    );
}

#[test]
fn the_querys_filters_bound_what_is_proposed() {
    let w = world(&[HOME]);
    let says = Says::default();
    let with = set(&MODEL, 1, LIMIT, &says);
    assert_eq!(ask(&w, ASKS).facts().len(), 1);
    // The record is under the first mode, its default place, so a query
    // under that mode still searches it.
    let under = |place: &str| {
        let mut q = Query::new(ASKS);
        q.place = Some(place.to_string());
        q
    };
    let place = w.state.record(&w.reply(HOME)).unwrap().place.clone();
    assert_eq!(place.unwrap().place, "b1");
    let b = run(&w, w.vault(), &under("b1"), &caller(HERE), 0, &with).unwrap();
    assert_eq!(said(b.facts()), these(&[("Larch", "Weir", 100)]));
    assert_eq!(says.values(), ["Weir"]);
    // A query under another mode does not, nor one for records with a
    // verified citation, which this one has none of, and a place no
    // category names searches nothing.
    let mut cites = Query::new(ASKS);
    cites.cites = Some("1".to_string());
    for q in [under("b2"), cites, under("zz")] {
        let b = run(&w, w.vault(), &q, &caller(HERE), 0, &with).unwrap();
        assert_eq!(b.recalled, shipped(&w, &q, 0));
        let ran = b.bridge.as_ref().unwrap();
        assert_eq!((ran.pool, ran.put), (0, 0));
        assert!(b.facts().is_empty());
        // Proposed by hand all the same, it is refused for the filter.
        let by_hand = [at(home(&w, "Larch", "Weir"), 100)];
        let got = checked(&w, w.vault(), &q, 0, &by_hand, &with);
        assert!(got.facts.is_empty());
        assert_eq!(got.refused[0].why, [Reason::Filtered(0)]);
        assert_eq!(got.refused[0].why[0].code(), "filtered");
    }
    assert_eq!(says.values(), ["Weir"]);
    // A query the shipped recall refuses is refused, and nothing runs.
    let mut none = Query::new(ASKS);
    none.limit = 0;
    let refused = run(&w, w.vault(), &none, &caller(HERE), 0, &with);
    assert_eq!(refused, Err(vec![Refusal::LimitZero]));
}

#[test]
fn a_model_that_cannot_read_gives_a_notice_and_abstention_holds() {
    let w = world(&[HOME, "I live in Elm."]);
    let says = Says::default();
    // The test model with a limit of three words: the question has four.
    let short = TestModel::with_max_words(3).unwrap();
    let with = set(&short, 1, LIMIT, &says);
    let q = Query::new(ASKS);
    let b = run(&w, w.vault(), &q, &caller(HERE), 0, &with).unwrap();
    let ran = b.bridge.as_ref().unwrap();
    assert_eq!(
        ran.notice,
        Some(Notice::ModelFailed(ModelError::TooManyWords))
    );
    assert_eq!(ran.model, short.version());
    assert_eq!((ran.pool, ran.unread, ran.put), (2, 2, 0));
    assert!(b.facts().is_empty() && ran.refused.is_empty());
    assert_eq!(b.notice(), None);
    assert_eq!(b.recalled, shipped(&w, &q, 0));
    assert!(says.values().is_empty());
    // A statement over the limit has no entry and is never proposed, even
    // for a question the model can read.
    let q = Query::new("where settled");
    let b = run(&w, w.vault(), &q, &caller(HERE), 0, &with).unwrap();
    let ran = b.bridge.as_ref().unwrap();
    assert_eq!((ran.notice, ran.pool, ran.unread, ran.put), (None, 2, 2, 0));
    // The whole model reads both and proposes the nearer.
    let with = set(&MODEL, 60, LIMIT, &says);
    let b = run(&w, w.vault(), &q, &caller(HERE), 0, &with).unwrap();
    assert_eq!(said(b.facts()), these(&[("Larch", "Weir", 70)]));
    assert_eq!(b.bridge.as_ref().unwrap().unread, 0);
}

#[test]
fn similarity_reads_the_cited_statement_and_nothing_else_of_the_record() {
    // One reply with two statements. Read whole, it is 79 hundredths like
    // the question; each fact is scored by its own statement instead.
    let both = "Larch lives in Weir. Larch works at Cove.";
    let w = world(&[both]);
    let q = Query::new(ASKS);
    let says = Says::default();
    let found = proposed(&w, &q, 0, &set(&MODEL, 1, LIMIT, &says));
    let read: Vec<(&str, &str, u8)> = found
        .proposals
        .iter()
        .map(|p| {
            let c = &p.fact.rests_on[0];
            assert_eq!(c.record, w.reply(both));
            let statement = &both[c.statement.start..c.statement.end];
            (p.fact.predicate.as_str(), statement, p.score.get())
        })
        .collect();
    assert_eq!(
        read,
        [
            ("lives-in", HOME, 100),
            ("works-at", "Larch works at Cove.", 25)
        ]
    );
    assert_eq!((found.pool, found.unread, found.notice), (2, 0, None));
}

#[test]
fn similarity_lists_at_most_twenty_proposals() {
    // Twenty-two statements, all at least half like the question.
    let replies: Vec<String> = (0..22).map(|n| format!("Kin{n} lives in Dell.")).collect();
    let replies: Vec<&str> = replies.iter().map(String::as_str).collect();
    let w = world(&replies);
    let says = Says::default();
    let with = set(&MODEL, 1, LIMIT, &says);
    let found = proposed(&w, &Query::new(ASKS), 0, &with);
    assert_eq!((found.pool, found.proposals.len()), (22, usize::from(PUT)));
    assert!(found.proposals.iter().all(|p| p.score.get() >= 50));
    // Nearest first, and among equals by the fact's id.
    let key = |p: &Proposal| (std::cmp::Reverse(p.score), p.fact.id());
    assert!(found.proposals.windows(2).all(|p| key(&p[0]) < key(&p[1])));
    let b = ask(&w, ASKS);
    let ran = b.bridge.as_ref().unwrap();
    assert_eq!((ran.pool, ran.put, ran.left), (22, 5, 15));
    assert_eq!(b.facts().len(), usize::from(LIMIT));
}

/// Every file under a folder, by its path, with its bytes.
fn files(folder: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, out);
        } else {
            out.insert(path.clone(), std::fs::read(&path).unwrap());
        }
    }
}

/// A world with a fact of each standing: clean, tainted, withdrawn and
/// erased, and a second clean one.
fn mixed() -> World {
    let mut w = world(&[HOME, NEAR, HALF, TIED, AWAY]);
    let tainted = w.reply(HOME);
    flag(&mut w, "chat-0", &tainted);
    let withdrawn = w.reply(NEAR);
    w.act(&withdrawn, ActKind::Withdraw).unwrap();
    let erased = w.reply(TIED);
    w.erase(&erased);
    w
}

#[test]
fn the_same_log_gives_the_same_answer() {
    let mut w = mixed();
    let b = ask(&w, ASKS);
    assert_eq!(said(b.facts()), these(&[("Wren", "Cove", 50)]));
    assert_eq!(b.why_not(), ["tainted", "withdrawn"]);
    let ran = b.bridge.as_ref().unwrap();
    assert_eq!((ran.pool, ran.put, ran.refused.len()), (4, 3, 2));
    // Asked again, and after the fold and the index are rebuilt from the
    // log alone, the answer is the same, to the byte of its printed form.
    let again = ask(&w, ASKS);
    assert_eq!(again, b);
    replay(&mut w);
    let replayed = ask(&w, ASKS);
    assert_eq!(replayed, b);
    assert_eq!(format!("{replayed:?}"), format!("{b:?}"));
    // A second vault given the same chats and acts answers alike, fact for
    // fact and reason for reason.
    let other = ask(&mixed(), ASKS);
    assert_eq!(said(other.facts()), said(b.facts()));
    assert_eq!(other.why_not(), b.why_not());
}

#[test]
fn the_bridge_changes_no_stored_byte() {
    let w = mixed();
    let stored = |w: &World| {
        let mut held = BTreeMap::new();
        files(w.folder(), &mut held);
        (held, w.vault().facts().upto(Seq(u64::MAX)).to_vec())
    };
    let before = stored(&w);
    assert!(before.0.len() > 1 && before.1.len() > 10);
    let head = w.state.head();
    let index = w.ix.bytes();
    // The bridge with facts returned and refused, the shipped recall with
    // a hit, proposals on their own and proposals made by hand.
    let q = Query::new(ASKS);
    let says = Says::not(&[("Cove", "superseded")]);
    let with = set(&MODEL, 1, LIMIT, &says);
    assert_eq!(ask(&w, ASKS).facts().len(), 1);
    let none = run(&w, w.vault(), &q, &caller(HERE), 0, &with).unwrap();
    assert!(none.facts().is_empty());
    assert_eq!(none.bridge.as_ref().unwrap().refused.len(), 3);
    assert_eq!(ask(&w, "Robin").bridge, None);
    let found = proposed(&w, &q, 0, &with);
    assert_eq!(found.proposals.len(), 3);
    let by_hand = [at(home(&w, "Wren", "Cove"), 100)];
    assert_eq!(checked(&w, w.vault(), &q, 0, &by_hand, &with).put, 1);
    // Every file of the vault's folder holds the bytes it held, none is
    // new or gone, and the log, the fold and the index are where they
    // were: no similarity index was written beside the vault.
    let after = stored(&w);
    assert_eq!(
        after.0.keys().collect::<Vec<_>>(),
        before.0.keys().collect::<Vec<_>>()
    );
    assert!(after == before);
    assert_eq!((w.state.head(), w.ix.bytes()), (head, index));
}
