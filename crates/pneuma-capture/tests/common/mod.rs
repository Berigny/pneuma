//! Shared by the capture tests: vaults on either log under a scripted
//! clock, the events of synthetic sessions, and what a batch wrote.

#![allow(dead_code)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use evidence_store::{Clock, SeedSigner};
use pneuma_capture::{
    Client, HookEvent, Label, Origin, Prior, SessionRef, ToolKind, ToolPart, ToolUse, Turn,
};
use pneuma_match::Form;
use pneuma_profile::{Actor, Content, Data, Kind, Record, Seq, Subject, SubjectType, Timestamp};
use pneuma_vault::{
    open_keys, FileKeyStore, KeyFile, KeyStore, Ledger, NoFaults, Seams, SeededEntropy,
    SyncDurable, Vault, Written,
};

/// 2026-12-05T00:00:00Z, the first instant of period 5198 (foundation 6.1).
pub const T0: i64 = 1_796_428_800;

/// The project's scope key: made up for the tests.
pub const SCOPE: &str = "5c0be5c0be5c0be5c0be5c0be5c0be00";

/// The time `secs` seconds and `nanos` nanoseconds after `T0`.
pub fn t(secs: i64, nanos: u32) -> Timestamp {
    Timestamp {
        secs: T0 + secs,
        nanos,
    }
}

/// The shipped rule sets' records.
pub fn shipped(read: Seq, received: Timestamp) -> Vec<Record> {
    pneuma_decide::shipped().unwrap().records(read, received)
}

/// A test vault's folder and its key store's folder.
pub struct Rig {
    pub root: tempfile::TempDir,
}

impl Rig {
    pub fn new() -> Rig {
        Rig {
            root: tempfile::tempdir().unwrap(),
        }
    }

    pub fn dir(&self) -> PathBuf {
        self.root.path().join("vault")
    }

    fn kek(&self) -> PathBuf {
        self.root.path().join("kek")
    }

    fn store(&self) -> FileKeyStore<SyncDurable> {
        FileKeyStore::open(&self.kek(), &[], SyncDurable).unwrap()
    }

    /// A new vault on log `L` under `clock`, its entropy from `seed`.
    pub fn init<L: Ledger>(&self, clock: impl Clock + 'static, seed: &[u8]) -> Vault<L> {
        let seams = Seams {
            keys: Box::new(self.store()),
            entropy: Box::new(SeededEntropy::new(seed)),
            durable: Box::new(SyncDurable),
            faults: Box::new(NoFaults),
        };
        Vault::init(
            &self.dir(),
            seams,
            Box::new(clock),
            "capture-test",
            &SeedSigner::from_hex(&"5e".repeat(32)).unwrap(),
            [7; 32],
            &shipped,
        )
        .unwrap()
    }

    /// The key file as the key store opens it now.
    pub fn keys(&self) -> KeyFile {
        open_keys(&self.dir(), &self.store() as &dyn KeyStore).unwrap()
    }

    /// Every blob file under the vault folder.
    pub fn blob_files(&self) -> BTreeSet<PathBuf> {
        let mut out = BTreeSet::new();
        walk(&self.dir().join("blobs"), &mut out);
        out
    }
}

fn walk(dir: &Path, out: &mut BTreeSet<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            walk(&path, out);
        } else {
            out.insert(path);
        }
    }
}

/// The project setting that turns capture on, written by the person's
/// app before any capture.
pub fn setting(at: &str) -> Record {
    Record {
        kind: Kind::Setting,
        subject: Subject {
            kind: SubjectType::Scope,
            key: SCOPE.to_string(),
        },
        actor: Actor::Service,
        at: at.to_string(),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("client", Data::text("claude-code")),
            ("applies-to", Data::text("project")),
            ("capture", Data::text("on")),
            ("session", Data::List(Vec::new())),
        ])),
        data: Data::Map(Default::default()),
    }
}

/// A Claude Code session of this id.
pub fn session(id: &str) -> SessionRef {
    SessionRef {
        client: Client::ClaudeCode,
        id: id.as_bytes().to_vec(),
    }
}

/// Every provenance label.
pub fn all_labels() -> BTreeSet<Label> {
    Label::ALL.into_iter().collect()
}

/// A prompt, stop or display copy of a turn, with every label and no event
/// id.
pub fn turn(s: &str, turn: &str, bytes: &[u8]) -> Turn {
    Turn {
        session: session(s),
        turn: turn.as_bytes().to_vec(),
        event: None,
        bytes: bytes.to_vec(),
        labels: all_labels(),
        origin: Origin::Person,
        prior: Prior::NotGiven,
    }
}

pub fn prompt(s: &str, t: &str, bytes: &[u8]) -> HookEvent {
    HookEvent::PromptSubmitted(turn(s, t, bytes))
}

pub fn stop(s: &str, t: &str, bytes: &[u8]) -> HookEvent {
    HookEvent::ReplyStopped(turn(s, t, bytes))
}

pub fn display(s: &str, t: &str, bytes: &[u8]) -> HookEvent {
    HookEvent::ReplyDisplayed(turn(s, t, bytes))
}

pub fn tool(s: &str, t: &str, kind: &str, input: &[u8], output: &[u8]) -> HookEvent {
    HookEvent::ToolUsed(ToolUse {
        session: session(s),
        turn: t.as_bytes().to_vec(),
        kind: ToolKind::from_name(kind).unwrap(),
        input: ToolPart {
            form: Form::Json,
            bytes: input.to_vec(),
        },
        output: ToolPart {
            form: Form::Text,
            bytes: output.to_vec(),
        },
    })
}

pub fn end(s: &str) -> HookEvent {
    HookEvent::SessionEnded(session(s))
}

/// The record ids a batch wrote, in batch order.
pub fn ids(w: &Written) -> Vec<String> {
    w.receipts().iter().map(|r| r.reference.clone()).collect()
}

/// The log's head seq.
pub fn head<L: Ledger>(v: &Vault<L>) -> u64 {
    v.log().head().unwrap().seq
}
