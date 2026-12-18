//! The anchor file (contract section 14): the newest checkpoint of a log,
//! with its signature line and, since `pneuma-anchor/1`, every erasure
//! tombstone it covers with the proof of its entry, and since
//! `pneuma-anchor/2` every withdrawal and restore by the person, in the same
//! layout, kept by the person off the machine; its write, stopped by a fault
//! point after each step; and its check against a log, after growth by CER's
//! consistency proof and at equal size by the root. `pneuma-anchor/1` files,
//! which list no acts, and `pneuma-anchor/0` files, which list neither, are
//! still read.

use std::fs;
use std::path::Path;

use pneuma_evidence::json::{self, Value};
use pneuma_evidence::{attest, canon, object};
use pneuma_log::{merkle, parse_line, Body, Checkpoint, Entry};
use pneuma_profile::{check_profile, Actor, Content, Data, Kind, Record, RecordId};
use pneuma_store::{prove, LogRead};

use crate::custody::FaultPoint;
use crate::durable::{read_if_any, write_temp, Durable};
use crate::error::VaultError;

/// The anchor file's format id, its member `v`: the format the vault
/// writes, which lists the tombstones and the person's withdrawals and
/// restores (reading 81).
pub const ANCHOR_FORMAT: &str = "pneuma-anchor/2";

/// The second format id, which lists the tombstones and no acts; still
/// read.
pub const ANCHOR_FORMAT_1: &str = "pneuma-anchor/1";

/// The first format id, which lists no tombstones; still read.
pub const ANCHOR_FORMAT_0: &str = "pneuma-anchor/0";

/// The anchor file's members, in the order its canonical form sorts them.
pub const ANCHOR_MEMBERS: [&str; 10] = [
    "acts",
    "checkpoint",
    "head",
    "log_id",
    "root",
    "signature",
    "size",
    "store_key",
    "tombstones",
    "v",
];

/// The members of a `pneuma-anchor/1` file: all but `acts`.
pub const ANCHOR_MEMBERS_1: [&str; 9] = [
    "checkpoint",
    "head",
    "log_id",
    "root",
    "signature",
    "size",
    "store_key",
    "tombstones",
    "v",
];

/// The members of a `pneuma-anchor/0` file: all but `tombstones`.
pub const ANCHOR_MEMBERS_0: [&str; 8] = [
    "checkpoint",
    "head",
    "log_id",
    "root",
    "signature",
    "size",
    "store_key",
    "v",
];

/// The members of each tombstone or act an anchor file lists, in the order
/// its canonical form sorts them.
pub const TOMBSTONE_MEMBERS: [&str; 5] = ["entry", "id", "object", "proof", "seq"];

/// How many lines the file's walk asks the log for at a time.
const CHUNK: usize = 1024;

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

/// One erasure tombstone an anchor file lists (contract section 14.2), or,
/// in a `pneuma-anchor/2` file, one withdrawal or restore by the person
/// (reading 81): its entry and object as the log stores them, and the
/// inclusion proof of its entry in the tree the checkpoint signs, so that
/// the file alone shows the line is in the anchored log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnchorTombstone {
    /// The entry's seq.
    pub seq: u64,
    /// The tombstone's id, the entry's `ref`.
    pub id: String,
    /// The entry's canonical text, whose leaf hash the proof starts from.
    pub entry: String,
    /// The tombstone's object, as CER stores it.
    pub object: String,
    /// RFC 9162's path of the entry's leaf in the tree of the file's size,
    /// each hash `sha256:` and hex.
    pub proof: Vec<String>,
}

impl AnchorTombstone {
    /// The tombstone's record, when its object passes CER's object check
    /// under its id, in its canonical text, and the profile check, as a
    /// record of kind `erasure`.
    pub fn record(&self) -> Option<Record> {
        self.checked().filter(|r| r.kind == Kind::Erasure)
    }

    /// The act's record, when its object passes the same checks as an act
    /// by the person of kind `withdraw` or `restore` (reading 81).
    pub fn act(&self) -> Option<Record> {
        self.checked().filter(withdraw_or_restore)
    }

    /// The record the object holds, when it passes CER's object check under
    /// the line's id, in its canonical text, and the profile check.
    fn checked(&self) -> Option<Record> {
        let checked = object::check(self.object.as_bytes()).ok()?;
        if checked.id != self.id || canon::canonicalize(&checked.value) != self.object {
            return None;
        }
        check_profile(&checked.value).ok()
    }

    /// The record the tombstone erases, its subject.
    pub fn erases(&self) -> Option<RecordId> {
        self.record().and_then(|r| RecordId::parse(&r.subject.key))
    }

    /// Whether the line holds in a file of this log id, size and root: its
    /// entry is an object entry of the log at its seq naming its id; its
    /// object is of that id and of its list's kind, `of_kind`; and the
    /// proof takes the entry's leaf hash to the root at leaf `seq` - 1 of
    /// `size`.
    fn holds(&self, log_id: &str, size: u64, root: &merkle::Digest, of_kind: bool) -> bool {
        let Ok(entry) = Entry::parse(self.entry.as_bytes()) else {
            return false;
        };
        let canonical =
            json::parse(self.entry.as_bytes()).is_ok_and(|v| canon::canonicalize(&v) == self.entry);
        let proof: Option<Vec<merkle::Digest>> =
            self.proof.iter().map(|p| merkle::from_text(p)).collect();
        canonical
            && entry.log == log_id
            && entry.seq == self.seq
            && entry.kind == pneuma_log::Kind::Object
            && entry.reference == self.id
            && of_kind
            && proof.is_some_and(|proof| {
                merkle::verify_inclusion(
                    &merkle::leaf_hash(self.entry.as_bytes()),
                    self.seq - 1,
                    size,
                    &proof,
                    root,
                )
            })
    }

    fn to_value(&self) -> Value {
        let s = |t: &str| Value::String(t.to_string());
        Value::Object(vec![
            ("entry".into(), s(&self.entry)),
            ("id".into(), s(&self.id)),
            ("object".into(), s(&self.object)),
            (
                "proof".into(),
                Value::Array(self.proof.iter().map(|p| s(p)).collect()),
            ),
            ("seq".into(), s(&self.seq.to_string())),
        ])
    }

    /// One listed tombstone, read: exactly its five members, `seq` a
    /// decimal, `id` a hash, `entry` and `object` strings, and `proof` a
    /// list of at most 64 hashes. `bad-layout` otherwise.
    fn parse(value: &Value) -> Result<AnchorTombstone, VaultError> {
        let members = value.as_object().ok_or(VaultError::BadLayout)?;
        let names: Vec<&str> = members.iter().map(|(n, _)| n.as_str()).collect();
        if names != TOMBSTONE_MEMBERS {
            return Err(VaultError::BadLayout);
        }
        let text = |name: &str| {
            value
                .get(name)
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or(VaultError::BadLayout)
        };
        let proof = value
            .get("proof")
            .and_then(Value::as_array)
            .filter(|list| list.len() <= 64)
            .ok_or(VaultError::BadLayout)?
            .iter()
            .map(|p| {
                p.as_str()
                    .map(str::to_string)
                    .and_then(hash_text)
                    .ok_or(VaultError::BadLayout)
            })
            .collect::<Result<Vec<String>, VaultError>>()?;
        Ok(AnchorTombstone {
            seq: decimal(&text("seq")?).ok_or(VaultError::BadLayout)?,
            id: hash_text(text("id")?).ok_or(VaultError::BadLayout)?,
            entry: text("entry")?,
            object: text("object")?,
            proof,
        })
    }
}

/// One anchor file: the log's id and store key, its newest checkpoint as
/// the canonical text of the checkpoint object and of the witness line
/// that signs it, the checkpoint's size, head and root, and the erasure
/// tombstones it covers.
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
    /// Every erasure tombstone among the entries 1 to `size`, in seq
    /// order: `pneuma-anchor/1` and `/2`. None for a `pneuma-anchor/0` file,
    /// which lists none.
    pub tombstones: Option<Vec<AnchorTombstone>>,
    /// Every withdrawal and restore by the person among the entries 1 to
    /// `size`, in seq order: `pneuma-anchor/2` (reading 81). None for a
    /// `/1` or `/0` file, which lists none.
    pub acts: Option<Vec<AnchorTombstone>>,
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
    /// witness line by the store key that signs it, as the log stores them,
    /// and every erasure tombstone among the entries it covers, with the
    /// inclusion proof of its entry. `no-checkpoint` when the log has none;
    /// `store: S_IO` when the checkpoint's object or witness is not held, or
    /// a line it covers does not parse.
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
            tombstones: Some(lines_with_proofs(log, newest.size, Line::Erasure)?),
            acts: Some(lines_with_proofs(log, newest.size, Line::Act)?),
        })
    }

    /// The file's bytes: canonical JSON of its members, `size` in decimal,
    /// with no final line feed. With tombstone and act lists,
    /// `pneuma-anchor/2`: ten members, `tombstones` and `acts` lists and
    /// every other one a string. With a tombstone list alone,
    /// `pneuma-anchor/1`: nine members. Without, `pneuma-anchor/0`: eight
    /// members, every one a string.
    pub fn to_bytes(&self) -> Vec<u8> {
        let s = |t: &str| Value::String(t.to_string());
        let format = match (&self.tombstones, &self.acts) {
            (Some(_), Some(_)) => ANCHOR_FORMAT,
            (Some(_), None) => ANCHOR_FORMAT_1,
            (None, _) => ANCHOR_FORMAT_0,
        };
        let mut members = vec![
            ("v".into(), s(format)),
            ("log_id".into(), s(&self.log_id)),
            ("store_key".into(), s(&self.store_key)),
            ("checkpoint".into(), s(&self.checkpoint)),
            ("signature".into(), s(&self.signature)),
            ("size".into(), s(&self.size.to_string())),
            ("head".into(), s(&self.head)),
            ("root".into(), s(&self.root)),
        ];
        if let Some(list) = &self.tombstones {
            members.push((
                "tombstones".into(),
                Value::Array(list.iter().map(AnchorTombstone::to_value).collect()),
            ));
            if let Some(acts) = &self.acts {
                members.push((
                    "acts".into(),
                    Value::Array(acts.iter().map(AnchorTombstone::to_value).collect()),
                ));
            }
        }
        canon::canonicalize(&Value::Object(members)).into_bytes()
    }

    /// Read an anchor file. `bad-format` unless it is a JSON object whose
    /// `v` is `pneuma-anchor/2`, `/1` or `/0`; `bad-layout` unless it is
    /// canonical, holds exactly its format's members, each a string but
    /// `tombstones` and `acts`, `log_id`, `head` and `root` hashes,
    /// `store_key` an `ed25519:` key, and `size` a decimal from 1 to
    /// 2^53 - 1 with no leading zero; and `tombstones`, in `/1` and `/2`,
    /// and `acts`, in `/2`, lists of lines in their layout whose seqs rise
    /// and are at most `size`.
    pub fn parse(bytes: &[u8]) -> Result<AnchorFile, VaultError> {
        let value = json::parse(bytes).map_err(|_| VaultError::BadFormat)?;
        let layout: &[&str] = match value.get("v").and_then(Value::as_str) {
            Some(ANCHOR_FORMAT) => &ANCHOR_MEMBERS,
            Some(ANCHOR_FORMAT_1) => &ANCHOR_MEMBERS_1,
            Some(ANCHOR_FORMAT_0) => &ANCHOR_MEMBERS_0,
            _ => return Err(VaultError::BadFormat),
        };
        let members = value.as_object().ok_or(VaultError::BadFormat)?;
        let names: Vec<&str> = members.iter().map(|(n, _)| n.as_str()).collect();
        if canon::canonicalize(&value).as_bytes() != bytes || names != layout {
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
        if !pneuma_log::genesis::is_store_key(&store_key) {
            return Err(VaultError::BadLayout);
        }
        let size = decimal(&text("size")?).ok_or(VaultError::BadLayout)?;
        let tombstones = match value.get("tombstones") {
            Some(list) => Some(tombstone_list(list, size)?),
            None => None,
        };
        let acts = match value.get("acts") {
            Some(list) => Some(tombstone_list(list, size)?),
            None => None,
        };
        Ok(AnchorFile {
            log_id: hash("log_id")?,
            store_key,
            checkpoint: text("checkpoint")?,
            signature: text("signature")?,
            size,
            head: hash("head")?,
            root: hash("root")?,
            tombstones,
            acts,
        })
    }

    /// The store signer whose witness line signs this file's checkpoint,
    /// checked offline, with nothing but the file: the line is a witness
    /// attestation by the file's store key over the checkpoint object's id,
    /// and its signature verifies; the object's stored bytes are canonical
    /// and hash to that id; it is a checkpoint, by that signer, of the
    /// file's log id, size, head and root; each tombstone it lists is an
    /// erasure tombstone whose entry the checkpoint's tree holds at its seq
    /// (reading 73); and each act it lists is a withdrawal or restore by
    /// the person, held the same way (reading 81). None when any of these
    /// fails.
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
                )
            && self.tombstones_hold();
        holds.then_some(line.signer)
    }

    /// Whether every tombstone and act the file lists holds under its log
    /// id, size and root.
    fn tombstones_hold(&self) -> bool {
        let Some(root) = merkle::from_text(&self.root) else {
            return false;
        };
        let holds =
            |t: &AnchorTombstone, of_kind: bool| t.holds(&self.log_id, self.size, &root, of_kind);
        self.tombstones
            .iter()
            .flatten()
            .all(|t| holds(t, t.record().is_some()))
            && self
                .acts
                .iter()
                .flatten()
                .all(|a| holds(a, a.act().is_some()))
    }
}

/// `tombstones` or `acts`, read: a list of lines in their layout, at most
/// one per seq, in rising seq order, each seq at most the file's size.
fn tombstone_list(value: &Value, size: u64) -> Result<Vec<AnchorTombstone>, VaultError> {
    let list = value
        .as_array()
        .ok_or(VaultError::BadLayout)?
        .iter()
        .map(AnchorTombstone::parse)
        .collect::<Result<Vec<_>, _>>()?;
    let rising = list.windows(2).all(|w| w[0].seq < w[1].seq);
    if !rising || list.last().is_some_and(|t| t.seq > size) {
        return Err(VaultError::BadLayout);
    }
    Ok(list)
}

/// One erasure tombstone's line in a log, or one act's: its seq, its id,
/// its entry's canonical text and its object.
pub(crate) struct ErasureLine {
    pub(crate) seq: u64,
    pub(crate) id: String,
    pub(crate) entry: String,
    pub(crate) object: Value,
}

/// Which lines an anchor file lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Line {
    /// Erasure tombstones.
    Erasure,
    /// The person's withdrawals and restores (reading 81).
    Act,
}

/// Whether a record is an act by the person of kind `withdraw` or
/// `restore`.
fn withdraw_or_restore(r: &Record) -> bool {
    let act = match &r.content {
        Content::Inline(inline) => inline.get("act").and_then(Data::as_text),
        _ => None,
    };
    r.kind == Kind::Act
        && matches!(r.actor, Actor::Human { .. })
        && matches!(act, Some("withdraw" | "restore"))
}

/// The lines among a log's entries 1 to `size` whose object names the
/// erasure schema, read from the log's lines alone. `store: S_IO` when a
/// line does not parse.
pub(crate) fn erasure_lines(log: &dyn LogRead, size: u64) -> Result<Vec<ErasureLine>, VaultError> {
    object_lines(log, size, Line::Erasure)
}

/// The lines among a log's entries 1 to `size` whose object is of `which`:
/// an erasure tombstone, by its schema, or a withdrawal or restore by the
/// person, by its schema and the profile check. `store: S_IO` when a line
/// does not parse.
pub(crate) fn object_lines(
    log: &dyn LogRead,
    size: u64,
    which: Line,
) -> Result<Vec<ErasureLine>, VaultError> {
    let kind = match which {
        Line::Erasure => Kind::Erasure,
        Line::Act => Kind::Act,
    };
    let mut out = Vec::new();
    // Walked by a range, so no step can stall.
    for from in (1..=size).step_by(CHUNK) {
        for (seq, text) in log.lines(from, CHUNK)? {
            if seq > size {
                break;
            }
            let line = parse_line(text.as_bytes()).map_err(|_| VaultError::Store("S_IO"))?;
            let Body::Object(value) = line.body else {
                continue;
            };
            let of_kind = value
                .get("schema")
                .and_then(|s| s.get("ref"))
                .and_then(Value::as_str)
                == Some(kind.schema_ref());
            let listed = of_kind
                && (which == Line::Erasure
                    || check_profile(&value).is_ok_and(|r| withdraw_or_restore(&r)));
            if listed {
                out.push(ErasureLine {
                    seq,
                    id: line.entry.reference,
                    entry: line.entry_canonical,
                    object: value,
                });
            }
        }
    }
    Ok(out)
}

/// Every line of `which` among a log's entries 1 to `size`, with its
/// entry's canonical text and the inclusion proof of that entry in the
/// tree of `size` entries.
fn lines_with_proofs(
    log: &dyn LogRead,
    size: u64,
    which: Line,
) -> Result<Vec<AnchorTombstone>, VaultError> {
    let mut out = Vec::new();
    for line in object_lines(log, size, which)? {
        let proof = prove::inclusion(log, line.seq, size)?;
        out.push(AnchorTombstone {
            seq: line.seq,
            id: line.id,
            entry: line.entry,
            object: canon::canonicalize(&line.object),
            proof: proof.proof.iter().map(merkle::to_text).collect(),
        });
    }
    Ok(out)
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

/// Write an anchor file to `path` (contract section 14.4): to `.<name>.tmp`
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
        d.sync(&crate::open_for_sync(dir)?, dir)?;
        return Ok(());
    }
    let tmp = write_temp(dir, name, &bytes, d)?;
    faults.anchor_file(AnchorStep::Written)?;
    fs::rename(&tmp, path)?;
    faults.anchor_file(AnchorStep::Renamed)?;
    d.sync(&crate::open_for_sync(dir)?, dir)?;
    faults.anchor_file(AnchorStep::Synced)
}
