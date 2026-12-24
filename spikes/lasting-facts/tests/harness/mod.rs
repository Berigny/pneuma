//! The harness the spike's tests share: a vault in a throwaway folder, its
//! fold and both indexes in step with its log, and scripted chats written
//! through the capturer. It began in `prompt_pairs.rs` (E52-T08) and moved
//! here when E52-T02's tests needed it too, with its items made visible to
//! both and nothing else changed. Every word is made up.

// Each test file uses its own part of it, and helpers outside #[test]
// functions unwrap as the tests do.
#![allow(dead_code, clippy::unwrap_used)]

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex};

use pneuma_capture::{
    decode_body, Act, ActKind, Applies, CaptureError, Capturer, Client, HookEvent, Label, Memory,
    Origin, Prior, SessionRef, Settings, Switch, Turn,
};
use pneuma_lasting_facts::prompt_pairs::{pair_recall, Pairs, PromptGrade, PromptIndex};
use pneuma_match::Form;
use pneuma_profile::{FactLog, Kind, RecordId, Seq, Timestamp};
use pneuma_recall::{
    recall, Caller, ExactIndex, Query, RecallError, Reply as Recalled, TextSource, Verifier,
};
use pneuma_state::{State, StateError};
use pneuma_store::{Clock, MemLog};
use pneuma_vault::{
    BlobState, Durable, ErasureReason, Key, MemKeyStore, NoFaults, RecoverySecret, Seams,
    SeededEntropy, Vault, Written, X25519Seal,
};

/// 2026-12-05T00:00:00Z, the first instant of period 5198.
pub const T0: i64 = 1_796_428_800;
/// A period's length in seconds.
pub const PERIOD: i64 = 345_600;
pub const PERSON: &str = "human:5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e";
pub const HERE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
pub const ELSEWHERE: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// A clock a millisecond past its last reading each time.
#[derive(Clone)]
pub struct Ticking(pub Arc<Mutex<Timestamp>>);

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
pub struct NoSync;

impl Durable for NoSync {
    fn sync(&self, _: &std::fs::File, _: &Path) -> std::io::Result<()> {
        Ok(())
    }
}

pub struct Texts<'v>(pub &'v Vault<MemLog>);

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
pub struct Checks<'v> {
    pub vault: &'v Vault<MemLog>,
    pub fails: BTreeSet<RecordId>,
    pub made: Cell<usize>,
    pub of: RefCell<Vec<RecordId>>,
}

impl Verifier for Checks<'_> {
    fn verified(&self, record: &RecordId) -> Result<bool, RecallError> {
        self.made.set(self.made.get() + 1);
        self.of.borrow_mut().push(record.clone());
        Ok(!self.fails.contains(record) && self.vault.verified(record)?)
    }
}

/// A vault, its fold and both indexes in step with its log.
pub struct World {
    _dir: tempfile::TempDir,
    pub vault: Option<Vault<MemLog>>,
    pub clock: Ticking,
    pub state: State,
    pub ix: ExactIndex,
    pub prompts: PromptIndex,
    pub memory: Option<Memory>,
}

pub fn session(id: &str) -> SessionRef {
    SessionRef {
        client: Client::ClaudeCode,
        id: id.as_bytes().to_vec(),
    }
}

pub fn turn(chat: &str, id: &str, words: &str) -> Turn {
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
pub fn asked(chat: &str, id: &str, prompt: &str, reply: &str) -> Vec<HookEvent> {
    vec![
        HookEvent::PromptSubmitted(turn(chat, id, prompt)),
        HookEvent::ReplyStopped(turn(chat, id, reply)),
        HookEvent::ReplyDisplayed(turn(chat, id, reply)),
    ]
}

pub fn end(chat: &str) -> HookEvent {
    HookEvent::SessionEnded(session(chat))
}

/// Two turns in one chat and its end: the first is closed by the second's
/// prompt, so it is Thin at least and recall serves it.
pub fn chat(chat: &str, prompt: &str, reply: &str) -> Vec<HookEvent> {
    let mut out = asked(chat, "t1", prompt, reply);
    out.extend(asked(chat, "t2", "carry on", "carrying on"));
    out.push(end(chat));
    out
}

impl World {
    pub fn new() -> World {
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
    pub fn of(events: Vec<HookEvent>) -> World {
        let mut w = World::new();
        w.events(events);
        w
    }

    /// The throwaway folder the vault lives in.
    pub fn folder(&self) -> &Path {
        self._dir.path()
    }

    pub fn vault(&self) -> &Vault<MemLog> {
        self.vault.as_ref().unwrap()
    }

    pub fn capture<T>(&mut self, scope: &str, f: impl FnOnce(&mut Capturer<'_, MemLog>) -> T) -> T {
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

    pub fn events(&mut self, events: Vec<HookEvent>) -> Vec<RecordId> {
        self.events_in(HERE, events)
    }

    /// Deliver the events and give the ids written, in order.
    pub fn events_in(&mut self, scope: &str, events: Vec<HookEvent>) -> Vec<RecordId> {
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

    pub fn catch_up(&mut self) {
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
    pub fn id(&self, kind: Kind, words: &str) -> RecordId {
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

    pub fn prompt(&self, words: &str) -> RecordId {
        self.id(Kind::Prompt, words)
    }

    pub fn reply(&self, words: &str) -> RecordId {
        self.id(Kind::Turn, words)
    }

    pub fn erase(&mut self, id: &RecordId) {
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

    pub fn act(&mut self, id: &RecordId, act: ActKind) -> Result<(), CaptureError> {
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

    pub fn checks(&self, fails: &[&RecordId]) -> Checks<'_> {
        Checks {
            vault: self.vault(),
            fails: fails.iter().map(|r| (*r).clone()).collect(),
            made: Cell::new(0),
            of: RefCell::new(Vec::new()),
        }
    }

    pub fn ask_with(&self, checks: &Checks<'_>, q: &Query, later: i64) -> Pairs {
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

    pub fn ask(&self, words: &str) -> Pairs {
        self.ask_with(&self.checks(&[]), &Query::new(words), 0)
    }

    /// The ids the shipped recall gives for the same words.
    pub fn shipped(&self, words: &str) -> Vec<RecordId> {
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

pub fn caller(scope: &str) -> Caller {
    Caller {
        client: "claude-code".into(),
        scope: scope.into(),
        session: "cccccccccccccccccccccccccccccccc".into(),
    }
}

/// Three turns in one chat: the middle one follows a turn and is followed
/// by one, as in design 5's example.
pub fn mid_chat(prompt: &str, reply: &str) -> Vec<HookEvent> {
    let mut out = asked("a", "t1", "good morning", "morning");
    out.extend(asked("a", "t2", prompt, reply));
    out.extend(asked("a", "t3", "carry on", "carrying on"));
    out.push(end("a"));
    out
}

impl World {
    /// A world that grades prompts, after these events in a project whose
    /// capture is on.
    pub fn graded(events: Vec<HookEvent>) -> World {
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

    pub fn grading_without_setting() -> World {
        let mut w = World::new();
        let mut prompts = PromptIndex::graded(w.vault().term_key());
        for item in w.vault().facts().upto(Seq(u64::MAX)) {
            prompts.apply(item, &Texts(w.vault())).unwrap();
        }
        w.prompts = prompts;
        w
    }

    /// The transcript's copy of the prompt with these words.
    pub fn copied(&mut self, words: &str) -> bool {
        let id = self.prompt(words);
        let vault = self.vault.as_ref().unwrap();
        self.prompts.transcript(vault, &id, words.as_bytes())
    }

    pub fn grade(&self, words: &str) -> PromptGrade {
        self.prompts.grade(&self.prompt(words)).unwrap()
    }

    pub fn wait(&self, periods: i64) {
        self.clock.0.lock().unwrap().secs += periods * PERIOD;
    }

    pub fn ask_after(&self, words: &str, periods: i64) -> Pairs {
        self.ask_with(&self.checks(&[]), &Query::new(words), periods)
    }
}
