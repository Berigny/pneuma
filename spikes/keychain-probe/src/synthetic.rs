//! The synthetic vault: made with `pneuma-vault` on `SqliteLog` in a
//! folder the probe is given, with the system's randomness and clock and
//! the shipped rule sets, and captures of made-up words. As the vault's
//! own tests write them (`crates/pneuma-vault/tests/common/writes.rs`),
//! each capture is a prompt and a turn, each with its blob, and a witness
//! of the turn by the prompt.

use std::path::{Path, PathBuf};

use pneuma_profile::{
    seal, Actor, Content, Data, Kind, Record, RecordId, Seq, Subject, SubjectType, Timestamp,
};
use pneuma_store::{SqliteLog, SystemClock};
use pneuma_vault::{
    blob_folder, BlobId, CaptureBatch, ErasureReason, FileKeyStore, IdemKey, Key, NoFaults,
    OsEntropy, Seams, SyncDurable, Vault, X25519Seal, RECOVERY_LEN,
};

use crate::ProbeError;

/// The vault on the log the app will use.
pub type V = Vault<SqliteLog>;

/// The store's name.
pub const NAME: &str = "keychain-probe-vault";

/// The person who asks for each erasure: a made-up id.
pub const PERSON: &str = "human:5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e";

/// The made-up time every record carries.
const AT: &str = "2026-12-05T00:00:00.000Z";

/// The shipped rule sets' records.
pub fn shipped(read: Seq, received: Timestamp) -> Vec<Record> {
    match pneuma_decide::shipped() {
        Ok(sets) => sets.records(read, received),
        Err(_) => Vec::new(),
    }
}

/// The seams over the key store in `keys`, which must not lie in `vault`.
pub fn seams(keys: &Path, vault: &Path) -> Result<Seams, ProbeError> {
    Ok(Seams {
        keys: Box::new(FileKeyStore::open(keys, &[vault], SyncDurable)?),
        entropy: Box::new(OsEntropy),
        durable: Box::new(SyncDurable),
        faults: Box::new(NoFaults),
    })
}

/// A new vault in `vault`, with its key store in `keys`, whose key files
/// carry `recovery`, the recovery public key. The store key's seed is
/// drawn here and kept only in the key file, sealed.
pub fn init(vault: &Path, keys: &Path, recovery: [u8; RECOVERY_LEN]) -> Result<V, ProbeError> {
    pneuma_decide::shipped().map_err(|e| ProbeError::Unexpected(format!("rule sets: {e}")))?;
    std::fs::create_dir_all(vault)?;
    let seed = Key::draw(&mut OsEntropy)?;
    Ok(Vault::init(
        vault,
        seams(keys, vault)?,
        Box::new(SystemClock),
        NAME,
        &seed,
        recovery,
        &shipped,
    )?)
}

/// The vault in `vault`, opened with the key store in `keys`.
pub fn open(vault: &Path, keys: &Path) -> Result<V, ProbeError> {
    Ok(Vault::open(
        vault,
        seams(keys, vault)?,
        Box::new(SystemClock),
        &shipped,
    )?)
}

/// The words sealed in blob `i` of capture `n`.
pub fn words(n: u64, i: usize) -> Vec<u8> {
    format!("synthetic text {n}.{i}").into_bytes()
}

/// Write capture `n`, and return each blob record with its words.
pub fn write_capture(v: &mut V, n: u64) -> Result<Vec<(RecordId, Vec<u8>)>, ProbeError> {
    let mut batch = CaptureBatch::default();
    let mut out = Vec::new();
    for (i, make) in [prompt as fn(&str, u64) -> Record, turn]
        .into_iter()
        .enumerate()
    {
        let words = words(n, i);
        let plain = v.plain(&words, vec![idem(n, i)], &words)?;
        let record = make(&plain.content_hash()?, 1000 * n + i as u64);
        let rid = id(&record)?;
        let blob = v.seal_blob(&plain, &rid)?;
        batch.blobs.push((rid.clone(), blob));
        batch.records.push(record);
        out.push((rid, words));
    }
    batch.records.push(witness(&out[1].0, &out[0].0));
    v.write_capture(&batch)?;
    Ok(out)
}

/// Erase `record` as the person asks, with the vault's own recovery seal,
/// so the key file changes generation.
pub fn erase(v: V, record: &RecordId) -> Result<V, ProbeError> {
    let why = ErasureReason {
        by: PERSON.into(),
        kept: None,
    };
    let erased = v.erase(record, &why, &X25519Seal, &mut []);
    erased.result?;
    erased
        .vault
        .ok_or_else(|| ProbeError::Unexpected("the erasure left no vault".into()))
}

/// The one blob file of `record` in `vault`: its blob id and bytes.
pub fn blob_file(vault: &Path, record: &RecordId) -> Result<(BlobId, Vec<u8>), ProbeError> {
    let folder = blob_folder(vault, record);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&folder)?
        .map(|e| e.map(|e| e.path()))
        .collect::<Result<_, _>>()?;
    let (Some(path), true) = (files.pop(), files.is_empty()) else {
        return Err(ProbeError::Unexpected(format!(
            "not one blob file in {}",
            folder.display()
        )));
    };
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    let mut id = [0u8; 16];
    if name.len() != 32 {
        return Err(ProbeError::Unexpected(format!("blob file name {name}")));
    }
    for (i, b) in id.iter_mut().enumerate() {
        *b = u8::from_str_radix(&name[2 * i..2 * i + 2], 16)
            .map_err(|_| ProbeError::Unexpected(format!("blob file name {name}")))?;
    }
    Ok((BlobId::from_bytes(id), std::fs::read(&path)?))
}

/// A record's id.
fn id(r: &Record) -> Result<RecordId, ProbeError> {
    seal(r)
        .map(|(id, _)| id)
        .map_err(|e| ProbeError::Unexpected(format!("record: {e}")))
}

/// 32 hex digits from a number: a made-up random key.
fn key32(n: u64) -> String {
    format!("{n:032x}")
}

/// A made-up idempotency key for capture `n`'s `i`th blob.
fn idem(n: u64, i: usize) -> IdemKey {
    let mut key = [0; 32];
    key[..8].copy_from_slice(&n.to_be_bytes());
    key[8] = i as u8;
    IdemKey(key)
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

/// A turn whose blob's plaintext hashes to `hash`.
fn turn(hash: &str, n: u64) -> Record {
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
fn prompt(hash: &str, n: u64) -> Record {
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

/// A witness event of `record` by `copy`.
fn witness(record: &RecordId, copy: &RecordId) -> Record {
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
