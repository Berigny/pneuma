//! Shared by the verifier's tests: a synthetic vault holding one session
//! of three turns, A, B and C, each captured with its prompt, display
//! witness and stored default place, and the grade events the fold lists
//! after each capture, written as the next batch. Synthetic text only.

#![allow(dead_code)]
// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

use evidence_log::clock::format_millis;
use evidence_store::{Clock, SeedSigner};
use pneuma_profile::{
    deterministic_at, period_of, seal, Actor, Content, Data, Kind, Record, RecordId, Seq, Subject,
    SubjectType, Timestamp,
};
use pneuma_state::State;
use pneuma_vault::{
    blob_folder, CaptureBatch, FileKeyStore, IdemKey, Ledger, NoFaults, RecordCodes, Seams,
    SeededEntropy, SyncDurable, Vault,
};

/// 2026-12-05T09:00:00Z, in period 5198.
pub const T0: i64 = 1_796_461_200;

/// A clock one second later at each reading, from `T0`.
#[derive(Clone, Default)]
pub struct Ticks(Arc<AtomicI64>);

impl From<i64> for Ticks {
    /// A clock from `secs` seconds past `T0`.
    fn from(secs: i64) -> Ticks {
        Ticks(Arc::new(AtomicI64::new(secs)))
    }
}

impl Clock for Ticks {
    fn now(&self) -> Timestamp {
        Timestamp {
            secs: T0 + self.0.fetch_add(1, Ordering::SeqCst),
            nanos: 0,
        }
    }
}

/// The shipped rule sets' records.
pub fn shipped(read: Seq, received: Timestamp) -> Vec<Record> {
    pneuma_decide::shipped().unwrap().records(read, received)
}

/// 32 hex digits from a number: a made-up random key.
pub fn key32(n: u64) -> String {
    format!("{n:032x}")
}

/// The words of turn `n`'s prompt or reply: synthetic, and unlike any
/// text a record or file holds otherwise.
pub fn words(n: u64, reply: bool) -> String {
    let side = if reply { "reply" } else { "prompt" };
    format!("canary-{side}-{n} zebu quartz lilac")
}

/// A test vault: its folder, its key store's folder, and the ids of the
/// three turns and their prompts.
pub struct Session<L: Ledger> {
    pub root: tempfile::TempDir,
    pub vault: Vault<L>,
    pub turns: Vec<RecordId>,
    pub prompts: Vec<RecordId>,
}

/// The folder the vault lies in.
pub fn vault_dir(root: &Path) -> PathBuf {
    root.join("vault")
}

/// Fresh seams over the key store in `root`.
pub fn seams(root: &Path) -> Seams {
    Seams {
        keys: Box::new(FileKeyStore::open(&root.join("kek"), &[], SyncDurable).unwrap()),
        entropy: Box::new(SeededEntropy::new(b"verify")),
        durable: Box::new(SyncDurable),
        faults: Box::new(NoFaults),
    }
}

/// The profile data of a screen run that found nothing.
fn screen() -> Data {
    let zeros = || {
        Data::map(
            [
                "bearer",
                "jwt",
                "private-key",
                "provider-key",
                "secret-assign",
                "url-userinfo",
            ]
            .map(|k| (k, Data::text("0"))),
        )
    };
    Data::map([
        ("version", Data::text("1")),
        ("redacted", zeros()),
        ("leftovers", zeros()),
    ])
}

fn labels() -> Data {
    Data::set(["actor", "client", "model", "prompt-origin", "turn-id"].map(Data::text))
}

fn self_subject(n: u64) -> Subject {
    Subject {
        kind: SubjectType::SelfKey,
        key: key32(n),
    }
}

pub fn of_record(id: &RecordId) -> Subject {
    Subject {
        kind: SubjectType::Record,
        key: id.to_string(),
    }
}

/// A record's id.
pub fn id(r: &Record) -> RecordId {
    seal(r).unwrap().0
}

/// The run stamp of an event a capture writes, read at the head before its
/// batch: no rule set ran.
fn stamp(read: Seq, received: Timestamp) -> Data {
    Data::map([
        ("read", Data::text(read.0.to_string())),
        ("period", Data::text(period_of(received).0.to_string())),
        ("rules", Data::List(Vec::new())),
        ("engine", Data::List(Vec::new())),
        ("conclusions", Data::List(Vec::new())),
        ("model", Data::List(Vec::new())),
    ])
}

impl<L: Ledger> Session<L> {
    /// A new vault with the project setting, capture on, and turns A, B
    /// and C, B with the "also" entry `b6`, each followed by the grade
    /// events due.
    pub fn new() -> Session<L> {
        Session::forged(&|_| {})
    }

    /// [`Session::new`] with each event due for B after C's capture, the
    /// last batch, changed by `forge` before it is written.
    pub fn forged(forge: &dyn Fn(&mut Record)) -> Session<L> {
        let root = tempfile::tempdir().unwrap();
        let signer = SeedSigner::from_hex(&"5e".repeat(32)).unwrap();
        let vault = Vault::init(
            &vault_dir(root.path()),
            seams(root.path()),
            Box::new(Ticks::default()),
            "verify-test",
            &signer,
            [7; 32],
            &shipped,
        )
        .unwrap();
        let mut s = Session {
            root,
            vault,
            turns: Vec::new(),
            prompts: Vec::new(),
        };
        s.setting();
        for n in 1..=3 {
            s.turn(n, if n == 2 { &["b6"] } else { &[] });
            let mut due = s.due();
            if n == 3 {
                let b = s.turns[1].to_string();
                due.iter_mut()
                    .filter(|e| e.subject.key == b)
                    .for_each(forge);
            }
            s.vault.append_events(&due).unwrap();
        }
        s
    }

    /// Close the vault, run `between` on its folder, and open it again
    /// with a clock 1000 seconds past `T0`.
    pub fn reopen_with(self, between: impl FnOnce()) -> Session<L> {
        let Session {
            root,
            vault,
            turns,
            prompts,
        } = self;
        drop(vault);
        between();
        let vault = Vault::open(
            &vault_dir(root.path()),
            seams(root.path()),
            Box::new(Ticks::from(1000)),
            &shipped,
        )
        .unwrap();
        Session {
            root,
            vault,
            turns,
            prompts,
        }
    }

    /// The vault folder.
    pub fn dir(&self) -> PathBuf {
        vault_dir(self.root.path())
    }

    /// The log's head seq.
    pub fn head(&self) -> Seq {
        Seq(evidence_store::LogRead::head(self.vault.log()).unwrap().seq)
    }

    /// The time captures carry: the last batch's.
    fn clock_at(&self) -> String {
        format_millis(self.vault.last_received())
    }

    fn setting(&mut self) {
        let rec = Record {
            kind: Kind::Setting,
            subject: Subject {
                kind: SubjectType::Scope,
                key: key32(1),
            },
            actor: Actor::Service,
            at: self.clock_at(),
            prev: Vec::new(),
            content: Content::Inline(Data::map([
                ("client", Data::text("claude-code")),
                ("applies-to", Data::text("project")),
                ("capture", Data::text("on")),
                ("session", Data::set([])),
            ])),
            data: Data::map(Vec::<(String, Data)>::new()),
        };
        self.vault.append_events(&[rec]).unwrap();
    }

    /// Turn `n`: its prompt, the previous turn's next prompt, the turn, its
    /// display witness and its stored default `b1` with `also`, in one
    /// capture batch.
    pub fn turn(&mut self, n: u64, also: &[&str]) {
        self.turn_with(n, also, 2, &|_, _| Vec::new());
    }

    /// [`Session::turn`] in chat session `session` (the turns of another
    /// than 2 with no previous turn), with the events `extra` gives, from
    /// the turn's id and the batch's stamp, last in its batch.
    pub fn turn_with(
        &mut self,
        n: u64,
        also: &[&str],
        session: u64,
        extra: &dyn Fn(&RecordId, Data) -> Vec<Record>,
    ) {
        let read = self.head();
        let received = self.vault.last_received();
        let at = self.clock_at();
        let mut batch = CaptureBatch::default();
        let common = |turn_key: u64| {
            vec![
                ("client", Data::text("claude-code")),
                ("scope", Data::text(key32(1))),
                ("session", Data::text(key32(session))),
                ("turn", Data::text(key32(turn_key))),
                ("labels", labels()),
                ("screen", screen()),
                ("flags", Data::set([])),
            ]
        };
        let prompt = seal_one(&mut self.vault, &mut batch, (n, 0, false), &|hash| {
            let mut data = common(100 + n);
            data.push(("origin", Data::text("person")));
            Record {
                kind: Kind::Prompt,
                subject: self_subject(10 + n),
                actor: Actor::Service,
                at: at.clone(),
                prev: Vec::new(),
                content: Content::Blob {
                    hash: hash.to_string(),
                },
                data: Data::map(data),
            }
        });
        let previous = self.turns.last().cloned().filter(|_| session == 2);
        if let Some(prev) = &previous {
            batch.records.push(Record {
                kind: Kind::NextPrompt,
                subject: of_record(prev),
                actor: Actor::Service,
                at: at.clone(),
                prev: Vec::new(),
                content: Content::Inline(Data::map([("prompt", Data::text(prompt.as_str()))])),
                data: Data::map(Vec::<(String, Data)>::new()),
            });
        }
        let turn = seal_one(&mut self.vault, &mut batch, (n, 1, true), &|hash| {
            let mut data = common(200 + n);
            data.push(("path", Data::text("hook-stop")));
            data.push(("prompt", Data::set([Data::text(prompt.as_str())])));
            data.push((
                "previous",
                Data::set(previous.iter().map(|p| Data::text(p.as_str()))),
            ));
            Record {
                kind: Kind::Turn,
                subject: self_subject(20 + n),
                actor: Actor::Service,
                at: at.clone(),
                prev: Vec::new(),
                content: Content::Blob {
                    hash: hash.to_string(),
                },
                data: Data::map(data),
            }
        });
        batch.records.push(Record {
            kind: Kind::Witness,
            subject: of_record(&turn),
            actor: Actor::Service,
            at: deterministic_at(received, &[]),
            prev: Vec::new(),
            content: Content::Inline(Data::map([("copy", Data::text(turn.as_str()))])),
            data: stamp(read, received),
        });
        batch.records.push(Record {
            kind: Kind::PlaceClaim,
            subject: of_record(&turn),
            actor: Actor::Service,
            at,
            prev: Vec::new(),
            content: Content::Inline(Data::map([
                ("address", Data::List(vec![Data::text("b1")])),
                (
                    "also",
                    Data::List(also.iter().map(|a| Data::text(*a)).collect()),
                ),
            ])),
            data: Data::map(Vec::<(String, Data)>::new()),
        });
        batch.records.extend(extra(&turn, stamp(read, received)));
        self.vault.write_capture(&batch).unwrap();
        self.prompts.push(prompt);
        self.turns.push(turn);
    }

    /// The events the fold lists as due at the head, written as one batch.
    pub fn grade(&mut self) {
        let due = self.due();
        if !due.is_empty() {
            self.vault.append_events(&due).unwrap();
        }
    }

    /// The events the fold lists as due at the head.
    pub fn due(&self) -> Vec<Record> {
        let sets = pneuma_decide::shipped().unwrap();
        let state = State::as_of(self.vault.facts(), self.head(), sets).unwrap();
        let now = state.head_period().unwrap();
        state.due_events(now).unwrap()
    }

    /// The newest grade event of a record.
    pub fn last_grade(&self, record: &RecordId) -> (RecordId, Record) {
        let items = pneuma_profile::FactLog::upto(self.vault.facts(), self.head());
        let item = items
            .iter()
            .rev()
            .find(|i| i.record.kind == Kind::Grade && i.record.subject.key == record.as_str())
            .unwrap();
        (item.id.clone(), item.record.clone())
    }

    /// Turn `n`, and the grade events due after it.
    pub fn another(&mut self, n: u64) {
        self.turn(n, &[]);
        let due = self.due();
        self.vault.append_events(&due).unwrap();
    }

    /// Each placed record's codes as of the head.
    pub fn codes(&self) -> RecordCodes {
        pneuma_verify::codes_as_of(self.vault.facts(), self.head()).unwrap()
    }

    /// Export the vault to `out` with its codes.
    pub fn export(&self, out: &Path) {
        self.vault.export(out, &self.codes()).unwrap();
    }

    /// The path of a record's one blob file.
    pub fn blob_path(&self, record: &RecordId) -> PathBuf {
        let folder = blob_folder(&self.dir(), record);
        let mut files: Vec<PathBuf> = fs::read_dir(&folder)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        assert_eq!(files.len(), 1);
        files.remove(0)
    }
}

/// Seal blob `i` of turn `n`, the reply's or the prompt's words, for the
/// record `rec` builds from its content hash, and add both to the batch.
fn seal_one<L: Ledger>(
    v: &mut Vault<L>,
    batch: &mut CaptureBatch,
    (n, i, reply): (u64, u8, bool),
    rec: &dyn Fn(&str) -> Record,
) -> RecordId {
    let text = words(n, reply);
    let mut key = [0; 32];
    key[..8].copy_from_slice(&n.to_be_bytes());
    key[8] = i;
    let plain = v
        .plain(text.as_bytes(), vec![IdemKey(key)], text.as_bytes())
        .unwrap();
    let record = rec(&plain.content_hash().unwrap());
    let rid = id(&record);
    let blob = v.seal_blob(&plain, &rid).unwrap();
    batch.blobs.push((rid.clone(), blob));
    batch.records.push(record);
    rid
}

/// Every file under a folder, with its bytes.
pub fn files_under(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            out.extend(files_under(&path));
        } else {
            let bytes = fs::read(&path).unwrap();
            out.push((path, bytes));
        }
    }
    out
}

/// Whether `needle` occurs in `hay`.
pub fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// Copy a folder and everything under it.
pub fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}
