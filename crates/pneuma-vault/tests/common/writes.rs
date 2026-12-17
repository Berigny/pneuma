//! Shared by the write tests: synthetic records, the seams with handles a
//! test keeps, and vaults on either log.

use std::cell::{Cell, RefCell};
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

use pneuma_log::clock::format_millis;
use pneuma_profile::{
    seal, Actor, Content, Data, Kind, Record, RecordId, Seq, Subject, SubjectType, Timestamp,
};
use pneuma_store::{Clock, LogRead, SeedSigner};
use pneuma_vault::{
    open_keys, BatchStep, CaptureBatch, Durable, FaultPoint, FileKeyStore, IdemKey, KeyFile,
    KeyStore, Ledger, Seams, SeededEntropy, Step, SyncDurable, Vault, VaultError,
};

/// The recovery public key every test vault carries: the public key of
/// [`recovery_secret`], which `recovery::init_writes_generation_1s_copy`
/// checks.
pub const RECOVERY: [u8; 32] = [
    218, 174, 110, 218, 191, 63, 42, 200, 136, 137, 140, 125, 238, 105, 22, 56, 108, 231, 129, 14,
    202, 57, 177, 238, 49, 24, 207, 24, 103, 111, 207, 115,
];

/// The test recovery secret's bytes: SHA-256 of a fixed label, made up for
/// the tests.
pub fn recovery_secret_bytes() -> [u8; 32] {
    use sha2::Digest;
    sha2::Sha256::digest(b"synthetic recovery secret").into()
}

/// The recovery secret whose public key is [`RECOVERY`].
pub fn recovery_secret() -> pneuma_vault::RecoverySecret {
    pneuma_vault::RecoverySecret::new(&recovery_secret_bytes()).unwrap()
}

/// The store's name.
pub const NAME: &str = "test-vault";

/// 2026-12-05T00:00:00Z, the first instant of period 5198.
pub const T0: i64 = 1_796_428_800;

/// The time `secs` seconds and `nanos` nanoseconds after `T0`.
pub fn t(secs: i64, nanos: u32) -> Timestamp {
    Timestamp {
        secs: T0 + secs,
        nanos,
    }
}

/// A time as CER writes it.
pub fn text(at: Timestamp) -> String {
    format_millis(at)
}

/// The store key: a seed made up for the tests.
pub fn signer() -> SeedSigner {
    SeedSigner::from_hex(&"5e".repeat(32)).unwrap()
}

/// The store key's seed, as `signer`'s, for the key file to seal.
pub fn store_seed() -> pneuma_vault::Key {
    pneuma_vault::Key::new(&[0x5e; 32]).unwrap()
}

/// The shipped rule sets' records.
pub fn shipped(read: Seq, received: Timestamp) -> Vec<Record> {
    pneuma_decide::shipped().unwrap().records(read, received)
}

/// The shipped sets with the decay set's `fade_out` moved from 3 to 4: the
/// same id under a new hash.
pub fn changed(read: Seq, received: Timestamp) -> Vec<Record> {
    let mut records = shipped(read, received);
    let text = pneuma_decide::TEXTS[5].replace("fade_out = 3", "fade_out = 4");
    let set = pneuma_rules::compile(pneuma_rules::parse_toml(&text).unwrap()).unwrap();
    records[5] = pneuma_decide::rule_set_record(&set, read, received);
    records
}

/// A clock one second later at each reading, from `T0`.
#[derive(Clone, Default)]
pub struct Ticks(Arc<AtomicI64>);

impl Ticks {
    /// Start the next reading at `T0` and `secs` seconds.
    pub fn now_from(&self, secs: i64) {
        self.0.store(secs, Ordering::SeqCst);
    }
}

impl Clock for Ticks {
    fn now(&self) -> Timestamp {
        t(self.0.fetch_add(1, Ordering::SeqCst), 0)
    }
}

/// What the recording seam saw: each sync's path, and for a sync of the
/// write-ahead log, the log's head seq as a fresh reader sees it then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Synced {
    /// A file or folder synced with a full flush.
    File(PathBuf),
    /// A file or folder handed to the drive, for a full flush later.
    Out(PathBuf),
    /// `store/log.db-wal` synced, with the head seq then.
    Wal(u64),
}

/// A durability seam that records each sync, then syncs.
#[derive(Clone, Default)]
pub struct Syncs(pub Rc<RefCell<Vec<Synced>>>);

impl Syncs {
    pub fn all(&self) -> Vec<Synced> {
        self.0.borrow().clone()
    }

    pub fn take(&self) -> Vec<Synced> {
        self.0.borrow_mut().drain(..).collect()
    }
}

impl Durable for Syncs {
    fn sync(&self, f: &File, path: &Path) -> io::Result<()> {
        let seen = if path.ends_with("log.db-wal") {
            let store = path.parent().unwrap();
            let reader = pneuma_store::SqliteReader::open(store).unwrap();
            Synced::Wal(reader.head().unwrap().seq)
        } else {
            Synced::File(path.to_path_buf())
        };
        self.0.borrow_mut().push(seen);
        pneuma_vault::sync_durable(f)
    }

    fn write_out(&self, f: &File, path: &Path) -> io::Result<()> {
        self.0.borrow_mut().push(Synced::Out(path.to_path_buf()));
        pneuma_vault::write_out(f)
    }
}

/// A capture batch's syncs when every blob and data key in it is new
/// (contract section 8.4): each blob's temporary file handed to the drive,
/// then each blob record's folder and `blobs/` handed on once, then the
/// key file's temporary file and the vault folder each flushed in full,
/// and on disk the write-ahead log last, at the batch's last seq.
pub fn capture_syncs(dir: &Path, batch: &CaptureBatch, wal: Option<u64>) -> Vec<Synced> {
    let mut want: Vec<Synced> = batch
        .blobs
        .iter()
        .map(|(r, b)| {
            Synced::Out(pneuma_vault::blob_folder(dir, r).join(format!(".{}.tmp", b.id.to_hex())))
        })
        .collect();
    want.extend(
        batch
            .blobs
            .iter()
            .map(|(r, _)| Synced::Out(pneuma_vault::blob_folder(dir, r))),
    );
    want.push(Synced::Out(dir.join(pneuma_vault::BLOBS)));
    want.push(Synced::File(dir.join(".keys.tmp")));
    want.push(Synced::File(dir.to_path_buf()));
    want.extend(wal.map(Synced::Wal));
    want
}

/// A fault point a test sets: the batch step to stop at once.
#[derive(Clone, Default)]
pub struct StopOnce(pub Rc<Cell<Option<BatchStep>>>);

impl StopOnce {
    pub fn at(&self, step: BatchStep) {
        self.0.set(Some(step));
    }
}

impl FaultPoint for StopOnce {
    fn at(&mut self, _step: Step) -> Result<(), VaultError> {
        Ok(())
    }

    fn batch(&mut self, step: BatchStep) -> Result<(), VaultError> {
        if self.0.get() == Some(step) {
            self.0.set(None);
            return Err(VaultError::Io(io::ErrorKind::Interrupted));
        }
        Ok(())
    }
}

/// A test vault's folder, its key store's folder, and the handles to its
/// seams.
pub struct Rig {
    pub root: tempfile::TempDir,
    pub syncs: Syncs,
    pub stop: StopOnce,
}

impl Rig {
    pub fn new() -> Rig {
        Rig {
            root: tempfile::tempdir().unwrap(),
            syncs: Syncs::default(),
            stop: StopOnce::default(),
        }
    }

    /// The vault folder.
    pub fn dir(&self) -> PathBuf {
        self.root.path().join("vault")
    }

    /// The key store's folder, beside the vault folder.
    pub fn kek(&self) -> PathBuf {
        self.root.path().join("kek")
    }

    /// The key store, opened again.
    pub fn store(&self) -> FileKeyStore<SyncDurable> {
        FileKeyStore::open(&self.kek(), &[], SyncDurable).unwrap()
    }

    /// Fresh seams over this rig's key store, entropy from `seed`.
    pub fn seams(&self, seed: &[u8]) -> Seams {
        Seams {
            keys: Box::new(self.store()),
            entropy: Box::new(SeededEntropy::new(seed)),
            durable: Box::new(self.syncs.clone()),
            faults: Box::new(self.stop.clone()),
        }
    }

    /// A new vault on log `L` under `clock`, with the shipped rule sets.
    pub fn init<L: Ledger>(&self, clock: impl Clock + 'static) -> Vault<L> {
        self.try_init(clock).unwrap()
    }

    pub fn try_init<L: Ledger>(&self, clock: impl Clock + 'static) -> Result<Vault<L>, VaultError> {
        Vault::init(
            &self.dir(),
            self.seams(b"writes"),
            Box::new(clock),
            NAME,
            &store_seed(),
            RECOVERY,
            &shipped,
        )
    }

    /// The key file as the key store opens it now.
    pub fn keys(&self) -> KeyFile {
        open_keys(&self.dir(), &self.store() as &dyn KeyStore).unwrap()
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

/// 32 hex digits from a number: a made-up random key.
pub fn key32(n: u64) -> String {
    format!("{n:032x}")
}

const AT: &str = "2026-12-05T00:00:00.000Z";

/// A turn whose blob's plaintext hashes to `hash`.
pub fn turn(hash: &str, n: u64) -> Record {
    Record {
        kind: Kind::Turn,
        subject: Subject {
            kind: SubjectType::SelfKey,
            key: key32(n),
        },
        actor: Actor::Service,
        at: AT.to_string(),
        prev: Vec::new(),
        content: Content::Blob {
            hash: hash.to_string(),
        },
        data: Data::map([
            ("client", Data::text("claude-code")),
            ("scope", Data::text(key32(1))),
            ("session", Data::text(key32(2))),
            ("turn", Data::text(key32(n))),
            ("path", Data::text("hook-stop")),
            ("prompt", Data::set([])),
            ("previous", Data::set([])),
            ("labels", Data::set([Data::text("client")])),
            ("screen", screen()),
            ("flags", Data::set([])),
        ]),
    }
}

/// A prompt whose blob's plaintext hashes to `hash`.
pub fn prompt(hash: &str, n: u64) -> Record {
    Record {
        kind: Kind::Prompt,
        subject: Subject {
            kind: SubjectType::SelfKey,
            key: key32(n),
        },
        actor: Actor::Service,
        at: AT.to_string(),
        prev: Vec::new(),
        content: Content::Blob {
            hash: hash.to_string(),
        },
        data: Data::map([
            ("client", Data::text("claude-code")),
            ("scope", Data::text(key32(1))),
            ("session", Data::text(key32(2))),
            ("turn", Data::text(key32(n))),
            ("origin", Data::text("person")),
            ("labels", Data::set([Data::text("client")])),
            ("screen", screen()),
            ("flags", Data::set([])),
        ]),
    }
}

/// A witness event of `record`: a deterministic event, whose `prev` is
/// always empty.
pub fn witness(record: &RecordId, copy: &RecordId) -> Record {
    Record {
        kind: Kind::Witness,
        subject: Subject {
            kind: SubjectType::Record,
            key: record.to_string(),
        },
        actor: Actor::Service,
        at: AT.to_string(),
        prev: Vec::new(),
        content: Content::Inline(Data::map([("copy", Data::text(copy.as_str()))])),
        data: Data::map([
            ("read", Data::text("2")),
            ("period", Data::text("5198")),
            ("rules", Data::List(Vec::new())),
            ("engine", Data::List(Vec::new())),
            ("conclusions", Data::List(Vec::new())),
            ("model", Data::List(Vec::new())),
        ]),
    }
}

/// A capture setting of scope `scope`, replacing `prev`: a kind whose
/// `prev` replaces within its subject and lane.
pub fn setting(scope: u64, capture: &str, prev: &[&RecordId]) -> Record {
    Record {
        kind: Kind::Setting,
        subject: Subject {
            kind: SubjectType::Scope,
            key: key32(scope),
        },
        actor: Actor::Service,
        at: AT.to_string(),
        prev: prev.iter().map(|&p| p.clone()).collect(),
        content: Content::Inline(Data::map([
            ("client", Data::text("claude-code")),
            ("applies-to", Data::text("project")),
            ("capture", Data::text(capture)),
            ("session", Data::set([])),
        ])),
        data: Data::map(Vec::<(String, Data)>::new()),
    }
}

/// A record's id.
pub fn id(r: &Record) -> RecordId {
    seal(r).unwrap().0
}

/// A made-up idempotency key for capture `n`'s `i`th blob: `n` and `i` in
/// its first nine bytes, so no two captures' keys meet.
pub fn idem(n: u64, i: usize) -> IdemKey {
    let mut key = [0; 32];
    key[..8].copy_from_slice(&n.to_be_bytes());
    key[8] = u8::try_from(i).unwrap();
    IdemKey(key)
}

/// A capture of turn `n`: its prompt and its turn, each with its blob, and
/// a witness of the turn by the prompt.
pub fn capture<L: Ledger>(v: &mut Vault<L>, n: u64) -> CaptureBatch {
    let mut batch = CaptureBatch::default();
    let mut ids = Vec::new();
    for (i, make) in [prompt as fn(&str, u64) -> Record, turn]
        .into_iter()
        .enumerate()
    {
        let words = format!("synthetic text {n}.{i}");
        let idem = idem(n, i);
        let plain = v
            .plain(words.as_bytes(), vec![idem], words.as_bytes())
            .unwrap();
        let record = make(
            &plain.content_hash().unwrap(),
            1000 * n + u64::try_from(i).unwrap(),
        );
        let rid = id(&record);
        let blob = v.seal_blob(&plain, &rid).unwrap();
        batch.blobs.push((rid.clone(), blob));
        batch.records.push(record);
        ids.push(rid);
    }
    batch.records.push(witness(&ids[1], &ids[0]));
    batch
}

/// The log's lines from seq 1, as text.
pub fn lines(log: &dyn LogRead) -> Vec<(u64, String)> {
    log.lines(1, usize::MAX).unwrap()
}

/// How many rule-set records the log holds.
pub fn rule_records(log: &dyn LogRead) -> usize {
    lines(log)
        .iter()
        .filter(|(_, l)| l.contains("\"pneuma/rules@1\""))
        .count()
}

/// The log's head seq.
pub fn head(log: &dyn LogRead) -> u64 {
    log.head().unwrap().seq
}

/// Each record folder under `blobs/`, and the blob files in it.
pub fn blob_files(dir: &Path) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    for folder in std::fs::read_dir(dir.join("blobs")).unwrap() {
        let folder = folder.unwrap();
        let mut files: Vec<String> = std::fs::read_dir(folder.path())
            .unwrap()
            .map(|f| f.unwrap().file_name().into_string().unwrap())
            .collect();
        files.sort();
        out.push((folder.file_name().into_string().unwrap(), files));
    }
    out.sort();
    out
}

/// The `received_at` of each seq, from the log's lines.
pub fn received(log: &dyn LogRead) -> Vec<(u64, String)> {
    lines(log)
        .into_iter()
        .map(|(seq, line)| {
            let v: serde_json::Value = serde_json::from_str(&line).unwrap();
            (seq, v["entry"]["received_at"].as_str().unwrap().to_string())
        })
        .collect()
}
