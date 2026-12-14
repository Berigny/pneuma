//! The anchor file `pneuma-anchor/0` (contract section 13): the newest
//! checkpoint of a log, with its signature line, kept by the person off the
//! machine; its write, stopped by a fault point after each step; and its
//! check against a log, after growth by CER's consistency proof and at
//! equal size by the root.

use std::fs::{self, File};
use std::path::Path;

use evidence_core::json::{self, Value};
use evidence_core::{attest, canon, object};
use evidence_log::{merkle, Checkpoint};
use evidence_store::{prove, LogRead};

use crate::custody::FaultPoint;
use crate::durable::{read_if_any, write_temp, Durable};
use crate::error::VaultError;

/// The anchor file's format id, its member `v`.
pub const ANCHOR_FORMAT: &str = "pneuma-anchor/0";

/// The anchor file's members, in the order its canonical form sorts them.
pub const ANCHOR_MEMBERS: [&str; 8] = [
    "checkpoint",
    "head",
    "log_id",
    "root",
    "signature",
    "size",
    "store_key",
    "v",
];

/// The largest size a log can reach: 2^53 - 1 (CER's seq limit).
const MAX_SIZE: u64 = (1 << 53) - 1;

/// The steps of a write of the anchor file, in order. A fault point stops
/// after any of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorStep {
    /// The file is written to its temporary name beside it, and synced.
    Written,
    /// The temporary file is renamed over the file's name.
    Renamed,
    /// The file's folder is synced: the write has ended.
    Synced,
}

impl AnchorStep {
    /// The steps, in order.
    pub const ALL: [AnchorStep; 3] = [AnchorStep::Written, AnchorStep::Renamed, AnchorStep::Synced];
}

/// One anchor file: the log's id and store key, its newest checkpoint as
/// the canonical text of the checkpoint object and of the witness line
/// that signs it, and the checkpoint's size, head and root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnchorFile {
    /// The log id: the genesis object's id.
    pub log_id: String,
    /// The store key, `ed25519:` and its base64url.
    pub store_key: String,
    /// The checkpoint object, as CER stores it.
    pub checkpoint: String,
    /// The witness attestation line that signs it, as CER stores it.
    pub signature: String,
    /// The number of entries the checkpoint covers.
    pub size: u64,
    /// The entry hash of the entry at `size`.
    pub head: String,
    /// The tree hash over the entries 1 to `size`.
    pub root: String,
}

/// Why an anchor file does not match a log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorMismatch {
    /// The log has another log id.
    LogId,
    /// The signature line does not sign the file's checkpoint under the
    /// log's store key and signer, or the checkpoint does not name the
    /// file's log id, size, head and root.
    Signature,
    /// The log's newest checkpoint covers fewer entries than the file's, or
    /// the log has none: the log is behind the file.
    Size,
    /// The log's entries do not give the file's root: at equal size the
    /// roots differ, and after growth the consistency proof fails, or CER
    /// refuses the proof as damage.
    Root,
}

impl AnchorMismatch {
    /// The four, in the order the check runs them.
    pub const ALL: [AnchorMismatch; 4] = [
        AnchorMismatch::LogId,
        AnchorMismatch::Signature,
        AnchorMismatch::Size,
        AnchorMismatch::Root,
    ];

    /// The stable code, which the verifier's `anchor-mismatch` names.
    pub fn code(self) -> &'static str {
        match self {
            AnchorMismatch::LogId => "log-id",
            AnchorMismatch::Signature => "signature",
            AnchorMismatch::Size => "size",
            AnchorMismatch::Root => "root",
        }
    }
}

/// What the check of an anchor file against a log found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorVerdict {
    /// The log's newest checkpoint has the file's size, and the log's
    /// entries give the file's root.
    Equal,
    /// The log's newest checkpoint covers this many entries, more than the
    /// file's, and a consistency proof from the file's size and root to it
    /// holds.
    Grown(u64),
    /// The file does not match the log.
    Mismatch(AnchorMismatch),
}

impl AnchorVerdict {
    /// Whether the file matches the log, at equal size or after growth.
    pub fn holds(self) -> bool {
        !matches!(self, AnchorVerdict::Mismatch(_))
    }
}

impl AnchorFile {
    /// The anchor file of a log's newest checkpoint: its object and the
    /// witness line by the store key that signs it, as the log stores them.
    /// `no-checkpoint` when the log has none; `store: S_IO` when the
    /// checkpoint's object or witness is not held.
    pub fn of(log: &dyn LogRead) -> Result<AnchorFile, VaultError> {
        let newest = log.checkpoints()?.pop().ok_or(VaultError::NoCheckpoint)?;
        let held = log.object(&newest.id)?.ok_or(VaultError::Store("S_IO"))?;
        let key = log.genesis().key.clone();
        // The witness lines among the checkpoint's attestations, then the
        // one by the store key.
        let witness = log
            .attestations(&newest.id)?
            .into_iter()
            .filter_map(|a| attest::parse(a.line.as_bytes()).ok().map(|p| (a, p)))
            .filter(|(_, p)| p.purpose == "witness")
            .find(|(_, p)| p.value.get("key").and_then(Value::as_str) == Some(&key))
            .map(|(a, _)| a)
            .ok_or(VaultError::Store("S_IO"))?;
        Ok(AnchorFile {
            log_id: log.log_id().to_string(),
            store_key: key,
            checkpoint: held.bytes,
            signature: witness.line,
            size: newest.size,
            head: newest.head,
            root: newest.root,
        })
    }

    /// The file's bytes: canonical JSON of its eight members, every one a
    /// string, `size` in decimal, with no final line feed.
    pub fn to_bytes(&self) -> Vec<u8> {
        let s = |t: &str| Value::String(t.to_string());
        let value = Value::Object(vec![
            ("v".into(), s(ANCHOR_FORMAT)),
            ("log_id".into(), s(&self.log_id)),
            ("store_key".into(), s(&self.store_key)),
            ("checkpoint".into(), s(&self.checkpoint)),
            ("signature".into(), s(&self.signature)),
            ("size".into(), s(&self.size.to_string())),
            ("head".into(), s(&self.head)),
            ("root".into(), s(&self.root)),
        ]);
        canon::canonicalize(&value).into_bytes()
    }

    /// Read an anchor file. `bad-format` unless it is a JSON object whose
    /// `v` is `pneuma-anchor/0`; `bad-layout` unless it is canonical, holds
    /// exactly the eight members, each a string, `log_id`, `head` and `root`
    /// hashes, `store_key` an `ed25519:` key, and `size` a decimal from 1 to
    /// 2^53 - 1 with no leading zero.
    pub fn parse(bytes: &[u8]) -> Result<AnchorFile, VaultError> {
        let value = json::parse(bytes).map_err(|_| VaultError::BadFormat)?;
        if value.get("v").and_then(Value::as_str) != Some(ANCHOR_FORMAT) {
            return Err(VaultError::BadFormat);
        }
        let members = value.as_object().ok_or(VaultError::BadFormat)?;
        let names: Vec<&str> = members.iter().map(|(n, _)| n.as_str()).collect();
        if canon::canonicalize(&value).as_bytes() != bytes || names != ANCHOR_MEMBERS {
            return Err(VaultError::BadLayout);
        }
        let text = |name: &str| {
            value
                .get(name)
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or(VaultError::BadLayout)
        };
        let hash = |name: &str| text(name).and_then(|t| hash_text(t).ok_or(VaultError::BadLayout));
        let store_key = text("store_key")?;
        if !evidence_log::genesis::is_store_key(&store_key) {
            return Err(VaultError::BadLayout);
        }
        let size = decimal(&text("size")?).ok_or(VaultError::BadLayout)?;
        Ok(AnchorFile {
            log_id: hash("log_id")?,
            store_key,
            checkpoint: text("checkpoint")?,
            signature: text("signature")?,
            size,
            head: hash("head")?,
            root: hash("root")?,
        })
    }

    /// The store signer whose witness line signs this file's checkpoint,
    /// checked offline, with nothing but the file: the line is a witness
    /// attestation by the file's store key over the checkpoint object's id,
    /// and its signature verifies; the object's stored bytes are canonical
    /// and hash to that id; it is a checkpoint, by that signer, of the
    /// file's log id, size, head and root. None when any of these fails.
    pub fn signed_by(&self) -> Option<String> {
        let line = attest::parse(self.signature.as_bytes()).ok()?;
        let checked = object::check(self.checkpoint.as_bytes()).ok()?;
        let named = Checkpoint::from_object(&checked).ok()?;
        let actor = checked
            .value
            .get("actor")
            .and_then(|a| a.get("id"))
            .and_then(Value::as_str);
        let holds = line.purpose == "witness"
            && line.object == checked.id
            && line.value.get("key").and_then(Value::as_str) == Some(self.store_key.as_str())
            && line.verify_signature().is_ok()
            && canon::canonicalize(&checked.value) == self.checkpoint
            && actor == Some(line.signer.as_str())
            && (named.log, named.size, named.head, named.root)
                == (
                    self.log_id.clone(),
                    self.size,
                    self.head.clone(),
                    self.root.clone(),
                );
        holds.then_some(line.signer)
    }
}

/// `"sha256:"` and 64 lowercase hex digits.
fn hash_text(text: String) -> Option<String> {
    object::is_hash(&text).then_some(text)
}

/// A decimal from 1 to 2^53 - 1 with no leading zero.
fn decimal(text: &str) -> Option<u64> {
    let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let n: u64 = text.parse().ok()?;
    (digits && !text.starts_with('0') && n <= MAX_SIZE).then_some(n)
}

/// Check an anchor file against a log (foundation 3.3, "Anchor file"), in
/// order: the log id; the signature line, offline, under the log's store
/// key and signer; then, against the log's newest checkpoint, at equal size
/// the root the log's entries give, through CER's inclusion proof of the
/// first entry, and after growth CER's consistency proof from the file's
/// size, checked against the file's root. A log whose newest checkpoint
/// covers fewer entries, or that has none, is behind the file.
pub fn check_anchor_file(log: &dyn LogRead, a: &AnchorFile) -> AnchorVerdict {
    use AnchorMismatch::{LogId, Root, Signature, Size};
    if a.log_id != log.log_id() {
        return AnchorVerdict::Mismatch(LogId);
    }
    let genesis = log.genesis();
    if a.store_key != genesis.key || a.signed_by().as_deref() != Some(genesis.signer.as_str()) {
        return AnchorVerdict::Mismatch(Signature);
    }
    let newest = match log.checkpoints() {
        Ok(list) => list.last().map(|c| c.size),
        Err(_) => return AnchorVerdict::Mismatch(Root),
    };
    let Some(size) = newest.filter(|&size| size >= a.size) else {
        return AnchorVerdict::Mismatch(Size);
    };
    let Some(root) = merkle::from_text(&a.root) else {
        return AnchorVerdict::Mismatch(Root);
    };
    let holds = if size == a.size {
        prove::inclusion(log, 1, size).is_ok_and(|p| p.root == root)
    } else {
        prove::consistency(log, a.size, size)
            .is_ok_and(|p| merkle::verify_consistency(a.size, size, &root, &p.new_root, &p.proof))
    };
    match (holds, size == a.size) {
        (false, _) => AnchorVerdict::Mismatch(Root),
        (true, true) => AnchorVerdict::Equal,
        (true, false) => AnchorVerdict::Grown(size),
    }
}

/// Write an anchor file to `path` (contract section 13.4): to `.<name>.tmp`
/// beside it, synced; renamed over `path`; the folder synced; a fault point
/// after each step. A retry that finds `path` already written succeeds only
/// if its bytes are identical: it writes nothing and syncs the folder once,
/// since a stop after the rename may have left the rename unsynced. Other
/// bytes there give `exists`.
pub fn write_anchor_file(
    path: &Path,
    a: &AnchorFile,
    d: &dyn Durable,
    faults: &mut dyn FaultPoint,
) -> Result<(), VaultError> {
    let bytes = a.to_bytes();
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or(VaultError::Io(std::io::ErrorKind::InvalidInput))?;
    // A bare file name has an empty parent: the working folder.
    let dir = Path::new(".").join(path.parent().unwrap_or(Path::new("")));
    let dir = dir.as_path();
    if let Some(found) = read_if_any(path)? {
        if found != bytes {
            return Err(VaultError::Exists);
        }
        d.sync(&File::open(dir)?, dir)?;
        return Ok(());
    }
    let tmp = write_temp(dir, name, &bytes, d)?;
    faults.anchor_file(AnchorStep::Written)?;
    fs::rename(&tmp, path)?;
    faults.anchor_file(AnchorStep::Renamed)?;
    d.sync(&File::open(dir)?, dir)?;
    faults.anchor_file(AnchorStep::Synced)
}
