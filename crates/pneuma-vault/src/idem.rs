//! The idempotency map (contract section 9): each live record's
//! idempotency keys and keyed witness hash, read from its blob, kept in
//! memory and sealed as a `pneuma-snapshot/0` file under the snapshot key.

use std::collections::BTreeMap;

use pneuma_profile::RecordId;
use zeroize::Zeroizing;

use crate::aead::{self, NONCE_LEN};
use crate::blob::{take, BlobPlain, IdemKey, IDEM_LEN, WITNESS_LEN};
use crate::entropy::Entropy;
use crate::error::VaultError;
use crate::hex;
use crate::key::Key;

/// The snapshot format id: the idempotency map's, and the index
/// snapshot's from F9.1a.
pub const SNAPSHOT_FORMAT: &str = "pneuma-snapshot/0";

/// The map's role in its snapshot header.
pub const IDEM_ROLE: &str = "idem";

/// The map's file in the vault folder.
pub const IDEM_FILE: &str = "idem";

/// A record id's digest: the 32 bytes its 64 hex digits spell.
const RECORD_LEN: usize = 32;

/// The 32 bytes of a record id's digest.
fn record_bytes(id: &RecordId) -> Result<[u8; RECORD_LEN], VaultError> {
    id.as_str()
        .strip_prefix("sha256:")
        .and_then(hex::decode_array)
        .ok_or(VaultError::Record)
}

/// The record id whose digest is these bytes.
fn record_of(bytes: &[u8; RECORD_LEN]) -> Result<RecordId, VaultError> {
    RecordId::parse(&format!("sha256:{}", hex::encode(bytes))).ok_or(VaultError::BadLayout)
}

/// The snapshot header: the format id, a zero byte, the role, a zero byte
/// and the seq, eight bytes big-endian. It is the AAD of the sealed body.
fn header(role: &str, seq: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(SNAPSHOT_FORMAT.len() + role.len() + 10);
    out.extend_from_slice(SNAPSHOT_FORMAT.as_bytes());
    out.push(0);
    out.extend_from_slice(role.as_bytes());
    out.push(0);
    out.extend_from_slice(&seq.to_be_bytes());
    out
}

/// Seal a snapshot body: its header, a fresh nonce, then the body sealed
/// under the snapshot key with the header as its AAD.
pub(crate) fn seal_snapshot(
    role: &str,
    seq: u64,
    body: &[u8],
    key: &Key,
    e: &mut dyn Entropy,
) -> Result<Vec<u8>, VaultError> {
    let mut file = header(role, seq);
    let mut nonce = [0; NONCE_LEN];
    e.fill(&mut nonce)?;
    let sealed = aead::seal(key, &nonce, &file, body)?;
    file.extend_from_slice(&nonce);
    file.extend_from_slice(&sealed);
    Ok(file)
}

/// Open a snapshot of this role: its seq and body. `bad-format` for
/// another format id or role, `bad-layout` when it is cut short,
/// `open-failed` when its tag does not match.
pub fn open_snapshot(file: &[u8], role: &str, key: &Key) -> Result<(u64, Vec<u8>), VaultError> {
    let (seq, body) = open_snapshot_body(file, role, key)?;
    Ok((seq, body.to_vec()))
}

pub(crate) fn open_snapshot_body(
    file: &[u8],
    role: &str,
    key: &Key,
) -> Result<(u64, Zeroizing<Vec<u8>>), VaultError> {
    let rest = file
        .strip_prefix(SNAPSHOT_FORMAT.as_bytes())
        .and_then(|r| r.strip_prefix(&[0]))
        .and_then(|r| r.strip_prefix(role.as_bytes()))
        .and_then(|r| r.strip_prefix(&[0]))
        .ok_or(VaultError::BadFormat)?;
    let (seq, rest) = take::<8>(rest)?;
    let (nonce, sealed) = take::<NONCE_LEN>(rest)?;
    let seq = u64::from_be_bytes(seq);
    let body = aead::open(key, &nonce, &header(role, seq), sealed)?;
    Ok((seq, body))
}

/// The map: every live record's idempotency keys and keyed witness hash,
/// complete through `seq`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct IdemMap {
    /// Every blob record at or before this seq has its rows, unless its
    /// blob did not open live.
    pub(crate) seq: u64,
    keys: BTreeMap<IdemKey, RecordId>,
    witness: BTreeMap<RecordId, [u8; WITNESS_LEN]>,
}

impl IdemMap {
    /// The record a key names, if any.
    pub(crate) fn get(&self, key: &IdemKey) -> Option<&RecordId> {
        self.keys.get(key)
    }

    /// Whether the map holds this record's rows.
    pub(crate) fn holds(&self, record: &RecordId) -> bool {
        self.witness.contains_key(record)
    }

    /// A live record's keyed witness hash.
    pub(crate) fn witness(&self, record: &RecordId) -> Option<[u8; WITNESS_LEN]> {
        self.witness.get(record).copied()
    }

    /// The keys that name this record.
    pub(crate) fn keys_of(&self, record: &RecordId) -> Vec<IdemKey> {
        self.keys
            .iter()
            .filter(|(_, r)| *r == record)
            .map(|(k, _)| *k)
            .collect()
    }

    /// Every other record whose keyed witness hash is this record's, if
    /// the map holds this record's.
    pub(crate) fn same_witness(&self, record: &RecordId) -> Vec<RecordId> {
        let Some(hash) = self.witness.get(record) else {
            return Vec::new();
        };
        self.witness
            .iter()
            .filter(|(r, h)| *r != record && *h == hash)
            .map(|(r, _)| r.clone())
            .collect()
    }

    /// An erased record's rows (contract section 15.4): its witness row and
    /// every key row that names it are dropped, except `kept`, which names
    /// it from now on as an erased row, unless the map names another record
    /// by it, as a key two records carry names the first.
    pub(crate) fn erase(&mut self, record: &RecordId, kept: Option<IdemKey>) {
        self.keys.retain(|key, r| r != record || Some(*key) == kept);
        if let Some(key) = kept {
            self.keys.entry(key).or_insert_with(|| record.clone());
        }
        self.witness.remove(record);
    }

    /// Add a live record's rows from its plaintext. A key that already
    /// names a record keeps it: the first record written with a key is the
    /// one its deliveries return.
    pub(crate) fn add(&mut self, record: &RecordId, plain: &BlobPlain) {
        for key in &plain.idem {
            self.keys.entry(*key).or_insert_with(|| record.clone());
        }
        self.witness.insert(record.clone(), plain.witness);
    }

    /// The body: the count of key rows in four bytes, big-endian, then
    /// each key and its record's digest by ascending key; then the count of
    /// witness rows and each record's digest and witness hash by ascending
    /// record.
    pub(crate) fn encode(&self) -> Result<Vec<u8>, VaultError> {
        let mut out = Vec::with_capacity(
            8 + self.keys.len() * (IDEM_LEN + RECORD_LEN)
                + self.witness.len() * (RECORD_LEN + WITNESS_LEN),
        );
        let count = |n: usize| u32::try_from(n).map_err(|_| VaultError::BadLayout);
        out.extend_from_slice(&count(self.keys.len())?.to_be_bytes());
        for (key, record) in &self.keys {
            out.extend_from_slice(&key.0);
            out.extend_from_slice(&record_bytes(record)?);
        }
        out.extend_from_slice(&count(self.witness.len())?.to_be_bytes());
        for (record, hash) in &self.witness {
            out.extend_from_slice(&record_bytes(record)?);
            out.extend_from_slice(hash);
        }
        Ok(out)
    }

    /// The map a body encodes, complete through `seq`; `bad-layout` when
    /// its rows are cut short or followed by more. Only the vault writes a
    /// body, sealed under the snapshot key, so its order is not checked.
    pub(crate) fn decode(seq: u64, body: &[u8]) -> Result<IdemMap, VaultError> {
        let mut map = IdemMap {
            seq,
            ..IdemMap::default()
        };
        let (count, mut rest) = take::<4>(body)?;
        for _ in 0..u32::from_be_bytes(count) {
            let (key, after) = take::<IDEM_LEN>(rest)?;
            let (record, after) = take::<RECORD_LEN>(after)?;
            map.keys.insert(IdemKey(key), record_of(&record)?);
            rest = after;
        }
        let (count, mut rest) = take::<4>(rest)?;
        for _ in 0..u32::from_be_bytes(count) {
            let (record, after) = take::<RECORD_LEN>(rest)?;
            let (hash, after) = take::<WITNESS_LEN>(after)?;
            map.witness.insert(record_of(&record)?, hash);
            rest = after;
        }
        if !rest.is_empty() {
            return Err(VaultError::BadLayout);
        }
        Ok(map)
    }

    /// The map's file: a snapshot of role `idem` at its seq.
    pub(crate) fn seal(&self, key: &Key, e: &mut dyn Entropy) -> Result<Vec<u8>, VaultError> {
        seal_snapshot(IDEM_ROLE, self.seq, &self.encode()?, key, e)
    }

    /// The map a file holds.
    pub(crate) fn open(file: &[u8], key: &Key) -> Result<IdemMap, VaultError> {
        let (seq, body) = open_snapshot(file, IDEM_ROLE, key)?;
        IdemMap::decode(seq, &body)
    }
}
