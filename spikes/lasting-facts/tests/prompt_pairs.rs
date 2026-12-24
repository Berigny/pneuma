//! E52-T08's cases (RULE-52-08): each session is written through the
//! capturer into a vault in a throwaway folder, indexed and folded from the
//! log, and asked through `pair_recall` with the vault checking each hit.
//! Every word is made up.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions.
#![allow(clippy::unwrap_used)]

#[path = "prompt_pairs/fact_support.rs"]
mod fact_support;

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex};

use pneuma_capture::{
    decode_body, encode_body, Act, ActKind, Applies, CaptureError, Capturer, Card, Client, Flag,
    HookEvent, Label, Memory, Origin, Paste, Prior, SessionRef, Settings, Shown, StoredPart,
    Switch, Turn,
};
use pneuma_grade::Grade;
use pneuma_lasting_facts::prompt_pairs::{
    pair_recall, Alone, Attached, Pair, Pairs, PromptGrade, PromptIndex, Reply,
};
use pneuma_match::Form;
use pneuma_place::PartKind;
use pneuma_profile::{
    deterministic_at, period_of, seal, Actor, Content, Data, FactLog, Kind, Record, RecordId, Seq,
    Subject, SubjectType, Timestamp,
};
use pneuma_recall::{
    recall, Caller, ExactIndex, Query, RecallError, Reply as Recalled, TextSource, Verifier,
};
use pneuma_state::{State, StateError};
use pneuma_store::{Clock, MemLog};
use pneuma_vault::{
    content_hash, BlobState, CaptureBatch, Durable, ErasureReason, IdemKey, Key, MemKeyStore,
    NoFaults, RecoverySecret, Seams, SeededEntropy, Vault, Written, X25519Seal,
};

/// 2026-12-05T00:00:00Z, the first instant of period 5198.
const T0: i64 = 1_796_428_800;
/// A period's length in seconds.
const PERIOD: i64 = 345_600;
const PERSON: &str = "human:5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e";
const HERE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const ELSEWHERE: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// A clock a millisecond past its last reading each time.
#[derive(Clone)]
struct Ticking(Arc<Mutex<Timestamp>>);

impl Clock for Ticking {
    fn now(&self) -> Timestamp {
        let mut t = self.0.lock().unwrap();
        let nanos = t.nanos + 1_000_000;
        *t = Timestamp {
            secs: t.secs + i64::from(nanos / 1_000_000_000),
            nanos: nanos % 1_000_000_000,
        };
        *t
    }
}

/// The vaults live in throwaway folders, and a sync changes no byte.
struct NoSync;

impl Durable for NoSync {
    fn sync(&self, _: &std::fs::File, _: &Path) -> std::io::Result<()> {
        Ok(())
    }
}

struct Texts<'v>(&'v Vault<MemLog>);

impl TextSource for Texts<'_> {
    fn parts(&self, record: &RecordId) -> Result<Option<Vec<(Form, String)>>, RecallError> {
        match self.0.open_blob(record)? {
            (BlobState::Live, Some(bytes)) => Ok(Some(
                decode_body(&bytes)
                    .unwrap()
                    .into_iter()
                    .map(|p| (p.form, String::from_utf8(p.bytes).unwrap()))
                    .collect(),
            )),
            _ => Ok(None),
        }
    }
}

/// The vault's check, with the records named failing it, counting its
/// calls.
struct Checks<'v> {
    vault: &'v Vault<MemLog>,
    fails: BTreeSet<RecordId>,
    made: Cell<usize>,
    of: RefCell<Vec<RecordId>>,
}

impl Verifier for Checks<'_> {
    fn verified(&self, record: &RecordId) -> Result<bool, RecallError> {
        self.made.set(self.made.get() + 1);
        self.of.borrow_mut().push(record.clone());
        Ok(!self.fails.contains(record) && self.vault.verified(record)?)
    }
}

/// A vault, its fold and both indexes in step with its log.
struct World {
    _dir: tempfile::TempDir,
    vault: Option<Vault<MemLog>>,
    clock: Ticking,
    state: State,
    ix: ExactIndex,
    prompts: PromptIndex,
    memory: Option<Memory>,
}

fn session(id: &str) -> SessionRef {
    SessionRef {
        client: Client::ClaudeCode,
        id: id.as_bytes().to_vec(),
    }
}

fn turn(chat: &str, id: &str, words: &str) -> Turn {
    Turn {
        session: session(chat),
        turn: id.as_bytes().to_vec(),
        event: None,
        bytes: words.as_bytes().to_vec(),
        labels: Label::ALL.into_iter().collect(),
        origin: Origin::Person,
        prior: Prior::NotGiven,
    }
}

/// A prompt and its reply, as the hooks deliver them.
fn asked(chat: &str, id: &str, prompt: &str, reply: &str) -> Vec<HookEvent> {
    vec![
        HookEvent::PromptSubmitted(turn(chat, id, prompt)),
        HookEvent::ReplyStopped(turn(chat, id, reply)),
        HookEvent::ReplyDisplayed(turn(chat, id, reply)),
    ]
}

fn end(chat: &str) -> HookEvent {
    HookEvent::SessionEnded(session(chat))
}

/// Two turns in one chat and its end: the first is closed by the second's
/// prompt, so it is Thin at least and recall serves it.
fn chat(chat: &str, prompt: &str, reply: &str) -> Vec<HookEvent> {
    let mut out = asked(chat, "t1", prompt, reply);
    out.extend(asked(chat, "t2", "carry on", "carrying on"));
    out.push(end(chat));
    out
}

impl World {
    fn new() -> World {
        let shipped = pneuma_decide::shipped().unwrap();
        let rules = |read: Seq, at: Timestamp| shipped.records(read, at);
        let dir = tempfile::tempdir().unwrap();
        let clock = Ticking(Arc::new(Mutex::new(Timestamp { secs: T0, nanos: 0 })));
        let mut entropy = SeededEntropy::new(b"prompt pairs");
        let recovery = RecoverySecret::draw(&mut entropy).unwrap().public();
        let vault = Vault::<MemLog>::init(
            &dir.path().join("vault"),
            Seams {
                keys: Box::new(MemKeyStore::new()),
                entropy: Box::new(entropy),
                durable: Box::new(NoSync),
                faults: Box::new(NoFaults),
            },
            Box::new(clock.clone()),
            "prompt-pairs",
            &Key::new(&[0x5e; 32]).unwrap(),
            recovery,
            &rules,
        )
        .unwrap();
        let ix = ExactIndex::new(vault.term_key());
        let prompts = PromptIndex::new(vault.term_key());
        let mut w = World {
            _dir: dir,
            vault: Some(vault),
            clock,
            state: State::new(shipped),
            ix,
            prompts,
            memory: None,
        };
        w.catch_up();
        w
    }

    /// A world after these events in the caller's own scope.
    fn of(events: Vec<HookEvent>) -> World {
        let mut w = World::new();
        w.events(events);
        w
    }

    fn vault(&self) -> &Vault<MemLog> {
        self.vault.as_ref().unwrap()
    }

    fn capture<T>(&mut self, scope: &str, f: impl FnOnce(&mut Capturer<'_, MemLog>) -> T) -> T {
        let shipped = pneuma_decide::shipped().unwrap();
        let kept = self.memory.take().filter(|_| scope == HERE);
        let vault = self.vault.as_mut().unwrap();
        let mut c = match kept {
            Some(m) => Capturer::resume(vault, m).unwrap(),
            None => Capturer::new(
                vault,
                shipped,
                scope,
                Box::new(SeededEntropy::new(scope.as_bytes())),
                Box::new(self.clock.clone()),
            )
            .unwrap()
            .with_settings(Settings {
                idle_ms: None,
                person: Some(PERSON.into()),
            })
            .unwrap(),
        };
        let out = f(&mut c);
        if scope == HERE {
            self.memory = Some(c.detach());
        }
        self.catch_up();
        out
    }

    fn events(&mut self, events: Vec<HookEvent>) -> Vec<RecordId> {
        self.events_in(HERE, events)
    }

    /// Deliver the events and give the ids written, in order.
    fn events_in(&mut self, scope: &str, events: Vec<HookEvent>) -> Vec<RecordId> {
        self.capture(scope, |c| {
            let mut out = Vec::new();
            for e in events {
                if let Written::New(receipts) = c.on_event(e).unwrap() {
                    out.extend(
                        receipts
                            .iter()
                            .filter_map(|r| RecordId::parse(&r.reference)),
                    );
                }
            }
            out
        })
    }

    fn catch_up(&mut self) {
        let vault = self.vault.as_ref().unwrap();
        let from = self.ix.seq();
        for item in vault.facts().upto(Seq(u64::MAX)) {
            if item.seq <= from {
                continue;
            }
            self.ix.apply(item, &Texts(vault)).unwrap();
            self.prompts.apply(item, &Texts(vault)).unwrap();
            // An act on a prompt is refused by the fold (see
            // `a_withdrawn_prompt_finds_nothing_...`); every other item is
            // taken.
            if let Err(refusal) = self.state.apply(item) {
                assert_eq!(item.record.kind, Kind::Act);
                assert_eq!(refusal.error, StateError::UnknownRecord);
            }
        }
    }

    /// The one record of `kind` whose words are exactly these.
    fn id(&self, kind: Kind, words: &str) -> RecordId {
        let vault = self.vault();
        let mut found = vault
            .facts()
            .upto(Seq(u64::MAX))
            .iter()
            .filter(|i| i.record.kind == kind)
            .filter(|i| {
                let parts = Texts(vault).parts(&i.id).unwrap().unwrap_or_default();
                parts.iter().any(|(_, t)| t == words)
            })
            .map(|i| i.id.clone());
        let first = found.next().unwrap();
        assert_eq!(found.next(), None, "{words}: more than one");
        first
    }

    fn prompt(&self, words: &str) -> RecordId {
        self.id(Kind::Prompt, words)
    }

    fn reply(&self, words: &str) -> RecordId {
        self.id(Kind::Turn, words)
    }

    fn erase(&mut self, id: &RecordId) {
        let why = ErasureReason {
            by: PERSON.into(),
            kept: None,
        };
        let erased = self
            .vault
            .take()
            .unwrap()
            .erase(id, &why, &X25519Seal, &mut []);
        self.vault = erased.vault;
        erased.result.unwrap();
        self.catch_up();
    }

    fn act(&mut self, id: &RecordId, act: ActKind) -> Result<(), CaptureError> {
        let event = format!("{}-{}", act.name(), self.ix.seq().0).into_bytes();
        let record = id.clone();
        self.capture(HERE, |c| {
            c.on_event(HookEvent::ActTaken(Act {
                session: session("a"),
                event,
                act,
                record,
                with: Vec::new(),
            }))
            .map(|_| ())
        })
    }

    fn checks(&self, fails: &[&RecordId]) -> Checks<'_> {
        Checks {
            vault: self.vault(),
            fails: fails.iter().map(|r| (*r).clone()).collect(),
            made: Cell::new(0),
            of: RefCell::new(Vec::new()),
        }
    }

    fn ask_with(&self, checks: &Checks<'_>, q: &Query, later: i64) -> Pairs {
        let at = Timestamp {
            secs: T0 + later * PERIOD + 3_600,
            nanos: 0,
        };
        pair_recall(
            &self.ix,
            &self.prompts,
            &self.state,
            checks,
            q,
            &caller(HERE),
            at,
        )
        .unwrap()
        .unwrap()
    }

    fn ask(&self, words: &str) -> Pairs {
        self.ask_with(&self.checks(&[]), &Query::new(words), 0)
    }

    /// The ids the shipped recall gives for the same words.
    fn shipped(&self, words: &str) -> Vec<RecordId> {
        let at = Timestamp {
            secs: T0 + 3_600,
            nanos: 0,
        };
        let r = recall(
            &self.ix,
            &self.state,
            self.vault(),
            &Query::new(words),
            &caller(HERE),
            at,
        );
        match r.unwrap() {
            Recalled::Answered(a) => a.answer.hits.into_iter().map(|h| h.record).collect(),
            Recalled::Refused(why) => panic!("refused: {why:?}"),
        }
    }
}

fn caller(scope: &str) -> Caller {
    Caller {
        client: "claude-code".into(),
        scope: scope.into(),
        session: "cccccccccccccccccccccccccccccccc".into(),
    }
}

/// The one answer, a reply: its version, prompt, siblings and terms.
fn one(p: &Pairs) -> (&Reply, &Attached, &[Reply], usize) {
    match p.pairs.as_slice() {
        [Pair::Reply {
            reply,
            prompt,
            siblings,
            terms,
        }] => (reply, prompt, siblings, *terms),
        other => panic!("not one reply: {other:?}"),
    }
}

/// An attached prompt's id, whose it is and its terms.
fn served(a: &Attached) -> (&RecordId, bool, usize) {
    match a {
        Attached::Prompt(p) => (&p.record, p.person, p.terms),
        other => panic!("no prompt: {other:?}"),
    }
}

/// The one answer, a prompt alone.
fn alone(p: &Pairs) -> (&RecordId, Alone) {
    match p.pairs.as_slice() {
        [Pair::Prompt { prompt, why }] => (&prompt.record, *why),
        other => panic!("not one prompt alone: {other:?}"),
    }
}

const ASKS: &str = "my sister prefers quokka stickers";
const SAYS: &str = "noted, marmalade it is";

#[test]
fn a_term_only_in_the_prompt_returns_its_reply_with_the_prompt() {
    let w = World::of(chat("a", ASKS, SAYS));
    // What the shipped recall misses today.
    assert_eq!(w.shipped("quokka"), []);
    let got = w.ask("quokka");
    let (reply, prompt, siblings, terms) = one(&got);
    assert_eq!(reply.record, w.reply(SAYS));
    assert_eq!(reply.terms, 0);
    assert_eq!(served(prompt), (&w.prompt(ASKS), true, 1));
    assert_eq!(terms, 1);
    assert!(siblings.is_empty());
    assert_eq!((got.abstain, got.why_not.len(), got.unknown), (None, 0, 0));
}

#[test]
fn a_term_only_in_the_reply_returns_the_reply_with_its_prompt() {
    let w = World::of(chat("a", ASKS, SAYS));
    let got = w.ask("marmalade");
    let (reply, prompt, _, terms) = one(&got);
    assert_eq!(reply.record, w.reply(SAYS));
    assert_eq!(w.shipped("marmalade"), std::slice::from_ref(&reply.record));
    assert_eq!(reply.terms, 1);
    assert_eq!(served(prompt), (&w.prompt(ASKS), true, 0));
    assert_eq!(terms, 1);
}

#[test]
fn a_term_in_both_and_a_term_in_each_give_one_answer() {
    let w = World::of(chat(
        "a",
        "is the quokka asleep",
        "the quokka sleeps soundly",
    ));
    let got = w.ask("quokka");
    let (reply, prompt, _, terms) = one(&got);
    assert_eq!((reply.terms, served(prompt).2, terms), (1, 1, 1));
    // One term from each: together they hold both, and neither is counted
    // twice.
    let got = w.ask("asleep soundly quokka zebra");
    let (reply, prompt, _, terms) = one(&got);
    assert_eq!((reply.terms, served(prompt).2, terms), (2, 2, 3));
    assert_eq!(got.unknown, 1);
}

/// One prompt answered twice, each version shown, then the next turn. Only
/// the version carried forward gains the next prompt, so the other stays
/// Collapsed until the person copies it.
fn answered_twice() -> World {
    let mut events = asked("a", "t1", ASKS, "first try, marmalade");
    events.push(HookEvent::ReplyStopped(turn(
        "a",
        "t1",
        "second try, zephyr",
    )));
    events.push(HookEvent::ReplyDisplayed(turn(
        "a",
        "t1",
        "second try, zephyr",
    )));
    events.extend(asked("a", "t2", "carry on", "carrying on"));
    events.push(end("a"));
    World::of(events)
}

fn two_versions() -> World {
    let mut w = answered_twice();
    let first = w.reply("first try, marmalade");
    w.act(&first, ActKind::Copy).unwrap();
    w
}

#[test]
fn a_version_recall_skips_is_no_sibling() {
    let w = answered_twice();
    let got = w.ask("quokka");
    let (reply, _, siblings, _) = one(&got);
    assert_eq!(reply.record, w.reply("second try, zephyr"));
    assert!(siblings.is_empty());
}

#[test]
fn versions_of_one_reply_are_one_answer_with_the_others_as_siblings() {
    let w = two_versions();
    let (first, second) = (
        w.reply("first try, marmalade"),
        w.reply("second try, zephyr"),
    );
    let both = BTreeSet::from([first.clone(), second.clone()]);
    // Found by the prompt: one answer that holds both versions.
    let got = w.ask("quokka");
    let (reply, prompt, siblings, _) = one(&got);
    assert_eq!(served(prompt).0, &w.prompt(ASKS));
    assert_eq!(siblings.len(), 1);
    let held = BTreeSet::from([reply.record.clone(), siblings[0].record.clone()]);
    assert_eq!(held, both);
    // Found by one version's own words: that version leads.
    for (words, lead, other) in [("marmalade", &first, &second), ("zephyr", &second, &first)] {
        let got = w.ask(words);
        let (reply, _, siblings, _) = one(&got);
        assert_eq!((&reply.record, reply.terms), (lead, 1), "{words}");
        assert_eq!((&siblings[0].record, siblings[0].terms), (other, 0));
    }
    // Found by the prompt and by one version, that version leads too.
    for (words, lead) in [("quokka marmalade", &first), ("quokka zephyr", &second)] {
        let got = w.ask(words);
        let (reply, _, siblings, terms) = one(&got);
        assert_eq!((&reply.record, siblings.len(), terms), (lead, 1, 2));
    }
    // Each version keeps the fold's own grade and score.
    let got = w.ask("quokka");
    let (reply, _, siblings, _) = one(&got);
    for r in [reply, &siblings[0]] {
        let v = w.state.record(&r.record).unwrap();
        assert_eq!((r.grade, r.score), (v.graded.grade, v.score));
    }
}

#[test]
fn a_version_that_fails_its_check_gives_way_to_the_next() {
    let w = two_versions();
    let (first, second) = (
        w.reply("first try, marmalade"),
        w.reply("second try, zephyr"),
    );
    let q = Query::new("marmalade");
    let got = w.ask_with(&w.checks(&[&first]), &q, 0);
    // The failing version alone held the word, so nothing answers: another
    // version does not stand in for words it does not hold.
    assert!(got.pairs.is_empty());
    assert!(got.why_not.contains(&"none-verified"), "{:?}", got.why_not);
    // The prompt held this one, so the version that passes answers.
    let q = Query::new("quokka");
    for (fails, passes) in [(&first, &second), (&second, &first)] {
        let got = w.ask_with(&w.checks(&[fails]), &q, 0);
        let (reply, _, siblings, terms) = one(&got);
        assert_eq!((&reply.record, reply.terms, terms), (passes, 0, 1));
        assert!(siblings.is_empty());
    }
    let got = w.ask_with(&w.checks(&[&first, &second]), &q, 0);
    assert!(got.pairs.is_empty());
    assert!(got.why_not.contains(&"none-verified"), "{:?}", got.why_not);
}

#[test]
fn a_prompt_with_no_captured_reply_is_returned_alone_and_labelled() {
    let w = World::of(vec![
        HookEvent::PromptSubmitted(turn("a", "t1", ASKS)),
        end("a"),
    ]);
    let got = w.ask("quokka");
    assert_eq!(alone(&got), (&w.prompt(ASKS), Alone::NoReply));
    assert_eq!(Alone::NoReply.name(), "no-captured-reply");
    assert_eq!((got.abstain, got.why_not.len()), (None, 0));
    // It has no place and no citations, so a filter by either leaves it
    // out, and the query abstains.
    let mut q = Query::new("quokka");
    q.place = Some("b1".into());
    let got = w.ask_with(&w.checks(&[]), &q, 0);
    assert!(got.pairs.is_empty() && got.abstain.is_some());
    // Nor is one written after the period the caller asks from.
    let got = w.ask_with(&w.checks(&[]), &Query::new("quokka"), -1);
    assert!(got.pairs.is_empty() && got.abstain.is_some());
    // One that fails its check is not served.
    let id = w.prompt(ASKS);
    let got = w.ask_with(&w.checks(&[&id]), &Query::new("quokka"), 0);
    assert!(got.pairs.is_empty() && got.abstain.is_some());
}

#[test]
fn a_prompt_delivered_after_its_reply_is_not_called_unanswered() {
    let w = World::of(vec![
        HookEvent::ReplyStopped(turn("a", "t1", SAYS)),
        end("a"),
        HookEvent::PromptSubmitted(turn("a", "t1", ASKS)),
    ]);
    let got = w.ask("quokka");
    assert_eq!(alone(&got), (&w.prompt(ASKS), Alone::Unlinked));
}

#[test]
fn a_tainted_reply_keeps_its_label_and_the_prompt_takes_none() {
    let mut w = World::of(chat("a", ASKS, SAYS));
    let id = w.reply(SAYS);
    w.events(vec![HookEvent::TurnFlagged(Flag {
        session: session("a"),
        record: id.clone(),
    })]);
    assert!(w.state.record(&id).unwrap().tainted);
    let got = w.ask("quokka");
    let (reply, prompt, _, _) = one(&got);
    assert_eq!((&reply.record, reply.tainted), (&id, true));
    // The prompt is attached as itself: `PromptPart` has no field for a
    // grade or a label, and the fold holds no view of a prompt to give one.
    assert_eq!(served(prompt).0, &w.prompt(ASKS));
    assert!(w.state.record(&w.prompt(ASKS)).is_none());
    // A reply of another chat is not tainted by it.
    w.events(chat("b", "where do numbats live", "in the west"));
    let got = w.ask("numbats");
    assert!(!one(&got).0.tainted);
}

#[test]
fn an_erased_prompt_finds_nothing_and_is_not_shown() {
    let mut w = World::of(chat("a", ASKS, SAYS));
    let id = w.prompt(ASKS);
    let held = w.prompts.indexed();
    w.erase(&id);
    assert_eq!(w.prompts.indexed(), held - 1);
    let got = w.ask("quokka");
    assert!(got.pairs.is_empty() && got.abstain.is_some());
    assert_eq!(got.unknown, 1);
    // Its reply is still found by its own words, and says why the prompt
    // is missing without naming it.
    let got = w.ask("marmalade");
    assert_eq!(one(&got).1, &Attached::Held("erased"));
}

#[test]
fn a_withdrawn_prompt_finds_nothing_until_restored_and_the_fold_refuses_the_act() {
    let mut w = World::of(chat("a", ASKS, SAYS));
    let id = w.prompt(ASKS);
    // Capture has no way for the person to withdraw a prompt.
    assert_eq!(
        w.act(&id, ActKind::Withdraw),
        Err(CaptureError::Record),
        "capture refuses an act on a prompt"
    );
    // The vault takes one, and the fold then refuses the log's next item.
    let head = w.state.head();
    write_act(&mut w, &id, "withdraw");
    assert_eq!(w.state.head(), head);
    assert_eq!(w.prompts.seq(), Seq(head.0 + 1));
    let got = w.ask("quokka");
    assert!(got.pairs.is_empty() && got.abstain.is_some());
    assert_eq!(got.why_not.last(), Some(&"withdrawn"));
    let got = w.ask("marmalade");
    let (_, prompt, _, terms) = one(&got);
    assert_eq!((prompt, terms), (&Attached::Held("withdrawn"), 1));
    // A withdrawn prompt lends its reply no term.
    assert_eq!(one(&w.ask("marmalade quokka")).3, 1);
    write_act(&mut w, &id, "restore");
    assert_eq!(served(one(&w.ask("quokka")).1).0, &id);
}

/// The person's act on a record, appended to the vault past capture.
fn write_act(w: &mut World, id: &RecordId, act: &str) {
    let at = pneuma_log::clock::format_millis(w.clock.now());
    let record = Record {
        kind: Kind::Act,
        subject: Subject {
            kind: SubjectType::Record,
            key: id.to_string(),
        },
        actor: Actor::Human { id: PERSON.into() },
        at,
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("act", Data::text(act)),
            ("with", Data::set([])),
        ])),
        data: Data::map(Vec::<(String, Data)>::new()),
    };
    w.vault.as_mut().unwrap().append_events(&[record]).unwrap();
    w.catch_up();
}

#[test]
fn a_withdrawn_or_erased_reply_is_never_served_and_its_prompt_stands_alone() {
    let removed = |remove: &dyn Fn(&mut World, &RecordId)| {
        let mut w = World::of(chat("a", ASKS, SAYS));
        let id = w.reply(SAYS);
        remove(&mut w, &id);
        // The person took back the reply, not their own words.
        let got = w.ask("quokka");
        assert_eq!(alone(&got), (&w.prompt(ASKS), Alone::ReplyRemoved));
        assert!(w.ask("marmalade").pairs.is_empty());
    };
    removed(&|w, id| w.act(id, ActKind::Withdraw).unwrap());
    removed(&|w, id| w.erase(id));
    // With one version gone, the other is served and the removed one is no
    // sibling.
    let mut w = two_versions();
    let (first, second) = (
        w.reply("first try, marmalade"),
        w.reply("second try, zephyr"),
    );
    w.act(&first, ActKind::Withdraw).unwrap();
    let got = w.ask("quokka");
    let (reply, _, siblings, _) = one(&got);
    assert_eq!((&reply.record, siblings.len()), (&second, 0));
    // A withdrawn version's words support nothing: the version still served
    // does not hold them.
    let got = w.ask("marmalade");
    assert!(got.pairs.is_empty());
    assert_eq!(got.why_not.last(), Some(&"withdrawn"));
}

#[test]
fn a_card_comes_with_no_prompt_and_adds_none() {
    let mut w = World::new();
    // The card quotes what the model says the person asked. It is a card's
    // text, never the person's prompt.
    let card = "asked about quokka stickers, answered wombat";
    let id = w.events(vec![
        HookEvent::CaptureMode(session("card")),
        HookEvent::CardCalled(Card {
            session: session("card"),
            bytes: card.as_bytes().to_vec(),
        }),
        HookEvent::CardShown(Shown {
            session: session("card"),
            card: 1,
            hash: content_hash(card.as_bytes()),
        }),
    ]);
    assert!(id.contains(&w.reply(card)));
    assert_eq!(w.prompts.indexed(), 0);
    let got = w.ask("quokka");
    let (reply, prompt, siblings, _) = one(&got);
    assert_eq!((&reply.record, prompt), (&w.reply(card), &Attached::None));
    assert_eq!(reply.path.as_deref(), Some("card"));
    assert!(siblings.is_empty());
}

/// Write a turn or a prompt shaped as `like` with these words and fields, and with it,
/// in its batch, the events `with` gives for its id: what thin capture has
/// no event for.
fn write_turn(
    w: &mut World,
    like: &RecordId,
    words: &str,
    fields: &[(&str, Data)],
    with: impl FnOnce(&RecordId, Seq, Timestamp) -> Vec<Record>,
) -> RecordId {
    let facts = w.vault().facts();
    let mut record = facts.by_id(like).unwrap().record.clone();
    let head = facts.upto(Seq(u64::MAX)).last().unwrap();
    let (read, at) = (head.seq, head.received_at);
    let body = encode_body(&[StoredPart {
        kind: PartKind::Text,
        form: Form::Text,
        bytes: words.as_bytes().to_vec(),
    }])
    .unwrap();
    let key = content_hash(words.as_bytes());
    let v = w.vault.as_mut().unwrap();
    let mut idem = [0; 32];
    idem.copy_from_slice(&key.as_bytes()[key.len() - 32..]);
    let plain = v
        .plain(words.as_bytes(), vec![IdemKey(idem)], &body)
        .unwrap();
    record.content = Content::Blob {
        hash: plain.content_hash().unwrap(),
    };
    if let Data::Map(held) = &mut record.data {
        if held.contains_key("previous") {
            held.insert("previous".into(), Data::set([]));
        }
        for (name, value) in fields {
            held.insert((*name).into(), value.clone());
        }
    }
    let (id, _) = seal(&record).unwrap();
    let blob = v.seal_blob(&plain, &id).unwrap();
    let mut batch = CaptureBatch::default();
    batch.blobs.push((id.clone(), blob));
    batch.records.push(record);
    batch.records.extend(with(&id, read, at));
    v.write_capture(&batch).unwrap();
    w.catch_up();
    id
}

/// Quote `record` in replies of two sessions, shaped as `like`, which lifts
/// it out of Collapsed.
fn lift(w: &mut World, like: &RecordId, record: &RecordId) {
    for (session, words) in [("1", "one quotes it"), ("2", "another quotes it")] {
        let own = [("session", Data::text(session.repeat(32)))];
        write_turn(w, like, words, &own, |reply, read, at| {
            quotes(reply, record, read, at)
        });
    }
    let v = w.state.record(record).unwrap();
    assert_ne!(v.graded.grade, Grade::Collapsed, "{:?}", v.items);
}

/// The checks the evidence set reads a citation from: of the reply, that it
/// quotes the record; and of the record, that it verified for the reply.
fn quotes(reply: &RecordId, record: &RecordId, read: Seq, at: Timestamp) -> Vec<Record> {
    vec![
        checked("quote-match", reply, record, read, at),
        checked("verified", record, reply, read, at),
    ]
}

/// A check of `of`, naming `names`.
fn checked(name: &str, of: &RecordId, names: &RecordId, read: Seq, at: Timestamp) -> Record {
    let none = || Data::set([]);
    Record {
        kind: Kind::Check,
        subject: Subject {
            kind: SubjectType::Record,
            key: of.to_string(),
        },
        actor: Actor::Service,
        at: deterministic_at(at, &[]),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("check", Data::text(name)),
            ("record", Data::set([Data::text(names.as_str())])),
        ])),
        data: Data::map([
            ("read", Data::decimal(read.0)),
            ("period", Data::text(period_of(at).0.to_string())),
            ("rules", none()),
            ("engine", none()),
            ("conclusions", none()),
            ("model", none()),
        ]),
    }
}

#[test]
fn a_paste_comes_with_no_prompt_and_adds_none() {
    let text = "the numbat keeps a marmalade jar behind the third fence post by the creek";
    let mut w = World::of(chat("a", "where do numbats live", text));
    let before = w.prompts.indexed();
    let like = w.reply(text);
    let paste = w.events(vec![HookEvent::PasteReceived(Paste {
        session: session("a"),
        id: b"p1".to_vec(),
        bytes: text.as_bytes().to_vec(),
    })])[0]
        .clone();
    assert_eq!(w.prompts.indexed(), before);
    // Collapsed, it stays out, as the owner decided: only its capture is
    // served.
    assert_eq!(
        one(&w.ask("marmalade")).0.path.as_deref(),
        Some("hook-stop")
    );
    // Quoted by replies of two later chats, recall serves it, and it comes
    // with no prompt.
    lift(&mut w, &like, &paste);
    let got = w.ask("marmalade");
    let found = got.pairs.iter().find_map(|p| match p {
        Pair::Reply {
            reply,
            prompt,
            siblings,
            ..
        } if reply.record == paste => Some((reply, prompt, siblings.len())),
        _ => None,
    });
    let (reply, prompt, siblings) = found.unwrap();
    assert_eq!(reply.path.as_deref(), Some("paste"));
    assert_eq!((prompt, siblings), (&Attached::None, 0));
}

#[test]
fn an_automated_prompt_is_attached_and_never_found() {
    let mut events = chat("a", ASKS, SAYS);
    if let Some(HookEvent::PromptSubmitted(t)) = events.first_mut() {
        t.origin = Origin::Automated;
    }
    let w = World::of(events);
    assert!(w.ask("quokka").pairs.is_empty());
    let got = w.ask("marmalade");
    assert_eq!(served(one(&got).1), (&w.prompt(ASKS), false, 0));
}

#[test]
fn a_prompt_of_another_scope_is_never_returned() {
    let mut w = World::new();
    w.events_in(ELSEWHERE, chat("x", ASKS, SAYS));
    let theirs = w.prompt(ASKS);
    let got = w.ask("quokka marmalade");
    assert!(got.pairs.is_empty() && got.abstain.is_some());
    assert_eq!(got.unknown, 2);
    // Even a turn of this scope that names it: the turn is found by its own
    // words, with no prompt, and the prompt's words do not reach it.
    let like = w.reply(SAYS);
    let named = w.vault().facts().by_id(&like).unwrap().record.data.clone();
    assert_eq!(
        named.get("prompt").and_then(Data::as_list).unwrap(),
        [Data::text(theirs.as_str())]
    );
    let here = [("scope", Data::text(HERE))];
    let id = write_turn(&mut w, &like, "a zephyr in this scope", &here, |_, _, _| {
        Vec::new()
    });
    assert!(w.ask("quokka").pairs.is_empty());
    lift(&mut w, &like, &id);
    assert!(w.ask("quokka").pairs.is_empty());
    let checks = w.checks(&[]);
    let got = w.ask_with(&checks, &Query::new("zephyr"), 0);
    let (reply, prompt, _, _) = one(&got);
    assert_eq!((&reply.record, prompt), (&id, &Attached::None));
    assert!(!checks.of.borrow().contains(&theirs));
}

#[test]
fn a_prompt_goes_with_a_reply_recall_skips_for_age() {
    let w = World::of(chat("a", ASKS, SAYS));
    // A Thin reply ages out; its prompt does not outlast it.
    let got = w.ask_with(&w.checks(&[]), &Query::new("quokka"), 60);
    assert!(got.pairs.is_empty() && got.abstain.is_some());
    let aged = ["rolled-off", "expired", "faded"];
    assert!(
        got.why_not.iter().any(|r| aged.contains(r)),
        "{:?}",
        got.why_not
    );
}

#[test]
fn a_reply_found_only_by_a_prompt_that_fails_its_check_is_not_served() {
    let w = World::of(chat("a", ASKS, SAYS));
    let id = w.prompt(ASKS);
    let got = w.ask_with(&w.checks(&[&id]), &Query::new("quokka"), 0);
    assert!(got.pairs.is_empty());
    assert!(got.why_not.contains(&"none-verified"));
    // Found by its own words, it is, and the prompt is held back.
    let got = w.ask_with(&w.checks(&[&id]), &Query::new("marmalade"), 0);
    assert_eq!(one(&got).1, &Attached::Held("unverified"));
}

#[test]
fn the_limit_counts_answers_not_versions_and_the_answer_repeats() {
    let mut w = two_versions();
    for (n, c) in ["b", "c", "d"].into_iter().enumerate() {
        w.events(chat(
            c,
            &format!("quokka number {n}"),
            &format!("reply {n}"),
        ));
    }
    w.events(vec![
        HookEvent::PromptSubmitted(turn("e", "t1", "a lonely quokka")),
        end("e"),
    ]);
    let all = w.ask("quokka");
    assert_eq!(all.pairs.len(), 5);
    assert!(
        matches!(all.pairs[4], Pair::Prompt { .. }),
        "alone comes last"
    );
    for limit in 1..=5 {
        let mut q = Query::new("quokka");
        q.limit = limit;
        let checks = w.checks(&[]);
        let got = w.ask_with(&checks, &q, 0);
        assert_eq!(got.pairs, all.pairs[..limit as usize]);
        // No record is checked twice.
        assert_eq!(
            checks.of.borrow().iter().collect::<BTreeSet<_>>().len(),
            checks.made.get()
        );
    }
    // Rebuilt from the log alone, the index gives the same answer.
    let mut again = PromptIndex::new(w.vault().term_key());
    for item in w.vault().facts().upto(Seq(u64::MAX)) {
        again.apply(item, &Texts(w.vault())).unwrap();
    }
    w.prompts = again;
    assert_eq!(w.ask("quokka"), all);
}

#[test]
fn it_refuses_as_recall_does_and_asking_writes_nothing() {
    let mut w = World::of(chat("a", ASKS, SAYS));
    let head = w.vault().facts().upto(Seq(u64::MAX)).len();
    w.ask("quokka");
    assert_eq!(w.vault().facts().upto(Seq(u64::MAX)).len(), head);
    let at = Timestamp { secs: T0, nanos: 0 };
    let ask = |w: &World, q: &Query, c: &Caller| {
        pair_recall(&w.ix, &w.prompts, &w.state, w.vault(), q, c, at)
    };
    let mut q = Query::new("quokka");
    q.limit = 21;
    assert_eq!(
        ask(&w, &q, &caller(HERE)).unwrap().unwrap_err(),
        [pneuma_recall::Refusal::LimitAbove20]
    );
    let q = Query::new("quokka");
    assert_eq!(ask(&w, &q, &caller("x")), Err(RecallError::BadCaller));
    let ix = std::mem::replace(&mut w.ix, ExactIndex::new(&Key::new(&[1; 32]).unwrap()));
    assert_eq!(ask(&w, &q, &caller(HERE)), Err(RecallError::NotInStep));
    w.ix = ix;
    w.prompts = PromptIndex::new(w.vault().term_key());
    assert_eq!(ask(&w, &q, &caller(HERE)), Err(RecallError::NotInStep));
    // An item applied twice changes nothing.
    let item = w.vault().facts().upto(Seq(u64::MAX))[0].clone();
    w.prompts
        .apply(&item, &Texts(w.vault.as_ref().unwrap()))
        .unwrap();
    assert_eq!(
        w.prompts.apply(&item, &Texts(w.vault.as_ref().unwrap())),
        Err(RecallError::SeqOrder)
    );
}

// Graded prompts (the owner's decision, 2026-12-23).

/// Three turns in one chat: the middle one follows a turn and is followed
/// by one, as in design 5's example.
fn mid_chat(prompt: &str, reply: &str) -> Vec<HookEvent> {
    let mut out = asked("a", "t1", "good morning", "morning");
    out.extend(asked("a", "t2", prompt, reply));
    out.extend(asked("a", "t3", "carry on", "carrying on"));
    out.push(end("a"));
    out
}

impl World {
    /// A world that grades prompts, after these events in a project whose
    /// capture is on.
    fn graded(events: Vec<HookEvent>) -> World {
        // Capture is on by default and writes no setting for it, so it is
        // switched off and on again.
        let switch = |on| {
            HookEvent::CaptureSwitched(Switch {
                applies: Applies::Project(Client::ClaudeCode),
                on,
            })
        };
        let mut w = World::grading_without_setting();
        w.events(vec![switch(false), switch(true)]);
        w.events(events);
        w
    }

    fn grading_without_setting() -> World {
        let mut w = World::new();
        let mut prompts = PromptIndex::graded(w.vault().term_key());
        for item in w.vault().facts().upto(Seq(u64::MAX)) {
            prompts.apply(item, &Texts(w.vault())).unwrap();
        }
        w.prompts = prompts;
        w
    }

    /// The transcript's copy of the prompt with these words.
    fn copied(&mut self, words: &str) -> bool {
        let id = self.prompt(words);
        let vault = self.vault.as_ref().unwrap();
        self.prompts.transcript(vault, &id, words.as_bytes())
    }

    fn grade(&self, words: &str) -> PromptGrade {
        self.prompts.grade(&self.prompt(words)).unwrap()
    }

    fn wait(&self, periods: i64) {
        self.clock.0.lock().unwrap().secs += periods * PERIOD;
    }

    fn ask_after(&self, words: &str, periods: i64) -> Pairs {
        self.ask_with(&self.checks(&[]), &Query::new(words), periods)
    }
}

#[test]
fn a_prompt_with_its_transcript_copy_scores_as_its_reply_does() {
    let mut w = World::graded(mid_chat(ASKS, SAYS));
    // First, middle and last turn: design 5's Thin 60, Established 120 and
    // Thin 48.
    for (prompt, reply, grade, score) in [
        ("good morning", "morning", Grade::Thin, 60),
        (ASKS, SAYS, Grade::Established, 120),
        ("carry on", "carrying on", Grade::Thin, 48),
    ] {
        assert!(w.copied(prompt));
        let mine = w.grade(prompt);
        let its = w.state.record(&w.reply(reply)).unwrap();
        assert_eq!(mine.counts, its.counts, "{prompt}");
        assert_eq!((mine.grade, mine.score), (grade, score), "{prompt}");
        assert_eq!((its.graded.grade, its.score), (grade, score), "{reply}");
    }
    let got = w.ask("quokka");
    let Attached::Prompt(part) = one(&got).1 else {
        panic!("no prompt")
    };
    assert_eq!(part.graded, Some((Grade::Established, 120)));
}

#[test]
fn a_prompt_with_no_transcript_copy_is_collapsed_and_never_served() {
    let mut w = World::graded(mid_chat(ASKS, SAYS));
    let id = w.prompt(ASKS);
    let hidden = |w: &World| {
        assert_eq!(w.grade(ASKS).counts.constraint, 0);
        assert_eq!(w.grade(ASKS).grade, Grade::Collapsed);
        let got = w.ask("quokka");
        assert!(got.pairs.is_empty() && got.abstain.is_some());
        assert_eq!(got.why_not.last(), Some(&"collapsed"));
        // Its reply stands on its own grade, and the prompt is held back.
        let got = w.ask("marmalade");
        assert_eq!(one(&got).1, &Attached::Held("collapsed"));
    };
    hidden(&w);
    // A copy that differs is no witness, nor is one of another prompt.
    let vault = w.vault.as_ref().unwrap();
    assert!(!w
        .prompts
        .transcript(vault, &id, b"my sister prefers quokkas"));
    assert!(!w.prompts.transcript(vault, &id, b"carry on"));
    hidden(&w);
    // The same copy twice is one witness.
    assert!(w.copied(ASKS));
    assert!(!w.copied(ASKS));
    assert_eq!(w.grade(ASKS).counts.constraint, 1);
    assert_eq!(served(one(&w.ask("quokka")).1).0, &id);
}

#[test]
fn a_witness_alone_does_not_lift_a_prompt() {
    // Capture not switched on for the project, and no next prompt.
    let mut w = World::grading_without_setting();
    w.events(asked("a", "t1", ASKS, SAYS));
    w.events(vec![end("a")]);
    assert!(w.copied(ASKS));
    let g = w.grade(ASKS);
    assert_eq!((g.counts.constraint, g.counts.adaptation), (1, 0));
    assert_eq!(g.grade, Grade::Collapsed);
}

#[test]
fn an_automated_next_prompt_adds_nothing() {
    let after = |origin: Origin| {
        let mut next = turn("a", "t2", "the build ended");
        next.origin = origin;
        let mut events = asked("a", "t1", ASKS, SAYS);
        events.push(HookEvent::PromptSubmitted(next));
        events.push(end("a"));
        World::graded(events).grade(ASKS).counts.adaptation
    };
    assert_eq!(after(Origin::Person), 2);
    assert_eq!(after(Origin::Automated), 1);
}

#[test]
fn a_missing_label_and_a_shared_turn_id_each_cost_an_item() {
    let mut bare = turn("a", "t1", ASKS);
    bare.labels.remove(&Label::Model);
    let w = World::graded(vec![HookEvent::PromptSubmitted(bare), end("a")]);
    assert_eq!(w.grade(ASKS).counts.intact, 5);
    let mut w = World::graded(vec![
        HookEvent::PromptSubmitted(turn("a", "t1", ASKS)),
        end("a"),
    ]);
    let g = w.grade(ASKS);
    assert_eq!((g.counts.intact, g.counts.linked), (6, 1));
    // Capture writes one prompt a turn id. Should a log hold two, the id is
    // neither's, as the fold reads it for replies.
    let id = w.prompt(ASKS);
    write_turn(&mut w, &id, "or not", &[], |_, _, _| Vec::new());
    assert_eq!(w.grade(ASKS).counts.linked, 0);
    assert_eq!(w.grade("or not").counts.linked, 0);
}

#[test]
fn a_graded_prompt_with_no_reply_rolls_off_as_a_thin_reply_does() {
    let unanswered = vec![HookEvent::PromptSubmitted(turn("a", "t1", ASKS)), end("a")];
    let mut w = World::graded(unanswered.clone());
    assert!(w.copied(ASKS));
    let got = w.ask("quokka");
    assert_eq!(alone(&got), (&w.prompt(ASKS), Alone::NoReply));
    let [Pair::Prompt { prompt, .. }] = got.pairs.as_slice() else {
        panic!("not alone")
    };
    assert_eq!(prompt.graded.map(|g| g.0), Some(Grade::Thin));
    let got = w.ask_after("quokka", 1);
    assert!(got.pairs.is_empty() && got.abstain.is_some());
    assert_eq!(got.why_not.last(), Some(&"rolled-off"));
    // Ungraded, nothing ages it.
    let w = World::of(unanswered);
    assert_eq!(alone(&w.ask_after("quokka", 500)).1, Alone::NoReply);
}

#[test]
fn an_established_prompt_fades_after_three_ticks_counted_from_when_it_was_lifted() {
    let mut w = World::graded(mid_chat(ASKS, SAYS));
    assert!(w.copied(ASKS));
    assert_eq!(w.ask_after("quokka", 20).pairs.len(), 1);
    let got = w.ask_after("quokka", 21);
    assert!(got.pairs.is_empty());
    assert_eq!(got.why_not.last(), Some(&"faded"));
    // Witnessed only in period 8, it was Collapsed as period 7 started, so
    // that period gave no tick.
    let mut w = World::graded(mid_chat(ASKS, SAYS));
    w.wait(8);
    w.events(chat("b", "later", "later still"));
    assert!(w.copied(ASKS));
    assert_eq!(
        w.grade(ASKS).history.spans(),
        [(0, Grade::Collapsed), (9, Grade::Established)]
    );
    assert_eq!(w.ask_after("quokka", 27).pairs.len(), 1);
    assert!(w.ask_after("quokka", 28).pairs.is_empty());
    // A later version of its reply is the same link, so it moves nothing.
    let before = w.grade(ASKS);
    w.wait(8);
    let its = w.reply(SAYS);
    write_turn(&mut w, &its, "a later version", &[], |_, _, _| Vec::new());
    assert_eq!(w.grade(ASKS), before);
}

#[test]
fn a_graded_prompt_stands_when_its_reply_is_not_served() {
    // The reply was never displayed, so it has no witness.
    let mut events = asked("a", "t1", "good morning", "morning");
    events.push(HookEvent::PromptSubmitted(turn("a", "t2", ASKS)));
    events.push(HookEvent::ReplyStopped(turn("a", "t2", SAYS)));
    events.extend(asked("a", "t3", "carry on", "carrying on"));
    events.push(end("a"));
    let mut w = World::graded(events.clone());
    assert!(w.copied(ASKS));
    let its = w.state.record(&w.reply(SAYS)).unwrap();
    assert_eq!(its.graded.grade, Grade::Collapsed);
    let got = w.ask("quokka");
    assert_eq!(alone(&got), (&w.prompt(ASKS), Alone::ReplyNotServed));
    assert_eq!(Alone::ReplyNotServed.name(), "reply-not-served");
    // Ungraded, the prompt goes with its reply.
    assert!(World::of(events).ask("quokka").pairs.is_empty());
}

#[test]
fn a_prompt_alone_is_ordered_by_its_own_tier() {
    let mut events = mid_chat(ASKS, SAYS);
    events.extend(asked("b", "t1", "and you", "a quokka fan"));
    events.push(end("b"));
    let mut w = World::graded(events);
    assert!(w.copied(ASKS));
    let gone = w.reply(SAYS);
    w.act(&gone, ActKind::Withdraw).unwrap();
    let got = w.ask("quokka");
    let [Pair::Prompt { prompt, why }, Pair::Reply { reply, .. }] = got.pairs.as_slice() else {
        panic!("{:?}", got.pairs)
    };
    assert_eq!(
        (&prompt.record, *why),
        (&w.prompt(ASKS), Alone::ReplyRemoved)
    );
    assert_eq!(reply.grade, Grade::Thin);
    // The limit keeps the higher tier.
    let mut q = Query::new("quokka");
    q.limit = 1;
    let got = w.ask_with(&w.checks(&[]), &q, 0);
    assert_eq!(alone(&got).0, &w.prompt(ASKS));
}

#[test]
fn a_reply_takes_nothing_from_its_prompts_grade() {
    let mut w = World::graded(mid_chat(ASKS, SAYS));
    let before = w.state.record(&w.reply(SAYS)).unwrap().clone();
    assert!(w.copied(ASKS));
    assert_eq!(*w.state.record(&w.reply(SAYS)).unwrap(), before);
    // Nor does the prompt take its reply's taint label.
    let id = w.reply(SAYS);
    w.events(vec![HookEvent::TurnFlagged(Flag {
        session: session("a"),
        record: id,
    })]);
    let got = w.ask("quokka");
    assert!(one(&got).0.tainted);
    assert_eq!(w.grade(ASKS).grade, Grade::Established);
}
