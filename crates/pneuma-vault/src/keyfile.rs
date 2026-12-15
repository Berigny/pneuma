//! The key file format `pneuma-keys/0` (contract section 4): one
//! generation's keys, each wrapped under that generation's key-encryption
//! key, and the whole body sealed under it again.

use std::collections::BTreeMap;

use zeroize::Zeroizing;

use crate::aead::{self, NONCE_LEN, TAG_LEN};
use crate::blob::{take, BlobId, BLOB_ID_LEN};
use crate::entropy::Entropy;
use crate::error::VaultError;
use crate::key::{Key, KEY_LEN};

/// The key file's format id.
pub const KEYS_FORMAT: &str = "pneuma-keys/0";

/// The recovery public key's length in bytes.
pub const RECOVERY_LEN: usize = 32;

/// A wrapped key: its nonce, then the key sealed with its tag.
pub const WRAP_LEN: usize = NONCE_LEN + KEY_LEN + TAG_LEN;

/// The header: the format id, a zero byte, the generation and the nonce.
pub const KEYS_HEADER: usize = KEYS_FORMAT.len() + 1 + 8 + NONCE_LEN;

/// The shortest body: the recovery public key, the four named wraps and
/// the count.
pub const BODY_MIN: usize = RECOVERY_LEN + 4 * WRAP_LEN + 4;

/// One data key's entry in the body: its blob id and its wrap.
pub const ENTRY_LEN: usize = BLOB_ID_LEN + WRAP_LEN;

/// The four named keys, in the body's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The witness key, for the keyed witness hash.
    Witness,
    /// The id key, for idempotency keys.
    Id,
    /// The term key, for term ids.
    Term,
    /// The snapshot key, which seals the indexes and the idempotency map.
    Snapshot,
}

impl Role {
    /// The four roles, in the body's order.
    pub const ALL: [Role; 4] = [Role::Witness, Role::Id, Role::Term, Role::Snapshot];

    /// The role's name in its wrap's AAD.
    pub fn name(self) -> &'static str {
        match self {
            Role::Witness => "witness",
            Role::Id => "id",
            Role::Term => "term",
            Role::Snapshot => "snapshot",
        }
    }
}

/// The name in a data key's wrap AAD.
const DATA: &str = "data";

/// A key file's contents.
#[derive(Clone, Debug)]
pub struct KeyFile {
    /// The generation, which each key-file change after the first raises
    /// by one.
    pub generation: u64,
    /// The witness key.
    pub witness: Key,
    /// The id key.
    pub id: Key,
    /// The term key.
    pub term: Key,
    /// The snapshot key.
    pub snapshot: Key,
    /// The recovery public key, to which each generation's key-encryption
    /// key is sealed as its recovery copy (contract section 16).
    pub recovery: [u8; RECOVERY_LEN],
    /// Each record's data key, by its blob id.
    pub data: BTreeMap<BlobId, Key>,
}

impl KeyFile {
    /// Generation 1: the witness, id, term and snapshot keys drawn in that
    /// order, and no data keys.
    pub fn create(
        e: &mut dyn Entropy,
        recovery: [u8; RECOVERY_LEN],
    ) -> Result<KeyFile, VaultError> {
        Ok(KeyFile {
            generation: 1,
            witness: Key::draw(e)?,
            id: Key::draw(e)?,
            term: Key::draw(e)?,
            snapshot: Key::draw(e)?,
            recovery,
            data: BTreeMap::new(),
        })
    }

    /// The next generation: the same keys, but a fresh snapshot key.
    pub fn next(&self, e: &mut dyn Entropy) -> Result<KeyFile, VaultError> {
        let generation = self
            .generation
            .checked_add(1)
            .ok_or(VaultError::GenerationOverflow)?;
        Ok(KeyFile {
            generation,
            snapshot: Key::draw(e)?,
            ..self.clone()
        })
    }

    /// The named key of a role.
    pub fn named(&self, role: Role) -> &Key {
        match role {
            Role::Witness => &self.witness,
            Role::Id => &self.id,
            Role::Term => &self.term,
            Role::Snapshot => &self.snapshot,
        }
    }

    /// The file, sealed under the key-encryption key: each wrap's nonce is
    /// drawn in body order, then the outer nonce.
    pub fn seal(&self, kek: &Key, e: &mut dyn Entropy) -> Result<Vec<u8>, VaultError> {
        let g = self.generation;
        let count = u32::try_from(self.data.len()).map_err(|_| VaultError::BadLayout)?;
        let mut body = Zeroizing::new(Vec::with_capacity(BODY_MIN + self.data.len() * ENTRY_LEN));
        body.extend_from_slice(&self.recovery);
        for role in Role::ALL {
            body.extend_from_slice(&wrap(
                kek,
                e,
                &wrap_aad(g, role.name(), &[]),
                self.named(role),
            )?);
        }
        body.extend_from_slice(&count.to_be_bytes());
        for (id, key) in &self.data {
            body.extend_from_slice(id.as_bytes());
            body.extend_from_slice(&wrap(kek, e, &wrap_aad(g, DATA, id.as_bytes()), key)?);
        }
        let mut nonce = [0; NONCE_LEN];
        e.fill(&mut nonce)?;
        let head = keys_aad(g);
        let sealed = aead::seal(kek, &nonce, &head, &body)?;
        let mut file = Vec::with_capacity(KEYS_HEADER + sealed.len());
        file.extend_from_slice(&head);
        file.extend_from_slice(&nonce);
        file.extend_from_slice(&sealed);
        Ok(file)
    }

    /// The generation a key file's header names: `bad-format` without the
    /// format id and a zero byte, `bad-layout` when it is shorter than the
    /// least key file.
    pub fn generation_of(file: &[u8]) -> Result<u64, VaultError> {
        let rest = file
            .strip_prefix(KEYS_FORMAT.as_bytes())
            .and_then(|rest| rest.strip_prefix(&[0]))
            .ok_or(VaultError::BadFormat)?;
        if rest.len() < 8 + NONCE_LEN + BODY_MIN + TAG_LEN {
            return Err(VaultError::BadLayout);
        }
        Ok(u64::from_be_bytes(take::<8>(rest)?.0))
    }

    /// Open a key file of this generation, checking in order: the header
    /// (`generation_of`), the generation (`wrong-generation`), the outer
    /// tag (`open-failed`), the body's layout, its blob ids strictly
    /// ascending (`bad-layout`), then each wrap's tag (`open-failed`).
    pub fn open(file: &[u8], generation: u64, kek: &Key) -> Result<KeyFile, VaultError> {
        if KeyFile::generation_of(file)? != generation {
            return Err(VaultError::WrongGeneration);
        }
        let head = keys_aad(generation);
        let (nonce, sealed) = take::<NONCE_LEN>(&file[head.len()..])?;
        let body = aead::open(kek, &nonce, &head, sealed)?;
        let (recovery, rest) = take::<RECOVERY_LEN>(&body)?;
        let (wraps, rest) = take::<{ 4 * WRAP_LEN }>(rest)?;
        let (count, entries) = take::<4>(rest)?;
        let (entries, tail) = entries.as_chunks::<ENTRY_LEN>();
        if u32::try_from(entries.len()) != Ok(u32::from_be_bytes(count)) || !tail.is_empty() {
            return Err(VaultError::BadLayout);
        }
        let ids: Vec<BlobId> = entries
            .iter()
            .map(|e| take::<BLOB_ID_LEN>(e).map(|(id, _)| BlobId::from_bytes(id)))
            .collect::<Result<_, _>>()?;
        if ids.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err(VaultError::BadLayout);
        }
        let (named, _) = wraps.as_chunks::<WRAP_LEN>();
        let mut keys = Vec::with_capacity(4);
        for (role, w) in Role::ALL.iter().zip(named) {
            keys.push(unwrap(kek, &wrap_aad(generation, role.name(), &[]), w)?);
        }
        let mut data = BTreeMap::new();
        for (id, entry) in ids.into_iter().zip(entries) {
            let aad = wrap_aad(generation, DATA, id.as_bytes());
            data.insert(id, unwrap(kek, &aad, &entry[BLOB_ID_LEN..])?);
        }
        let [witness, id, term, snapshot] = <[Key; 4]>::try_from(keys)
            .unwrap_or_else(|_| unreachable!("four roles give four keys"));
        Ok(KeyFile {
            generation,
            witness,
            id,
            term,
            snapshot,
            recovery,
            data,
        })
    }
}

/// The outer AAD and the file's first bytes: the format id, a zero byte
/// and the generation in eight bytes, big-endian.
fn keys_aad(generation: u64) -> Vec<u8> {
    let mut aad = Vec::with_capacity(KEYS_FORMAT.len() + 9);
    aad.extend_from_slice(KEYS_FORMAT.as_bytes());
    aad.push(0);
    aad.extend_from_slice(&generation.to_be_bytes());
    aad
}

/// A wrap's AAD: the outer AAD, the role's name, a zero byte, and the blob
/// id for a data key.
fn wrap_aad(generation: u64, role: &str, blob: &[u8]) -> Vec<u8> {
    let mut aad = keys_aad(generation);
    aad.extend_from_slice(role.as_bytes());
    aad.push(0);
    aad.extend_from_slice(blob);
    aad
}

fn wrap(kek: &Key, e: &mut dyn Entropy, aad: &[u8], key: &Key) -> Result<Vec<u8>, VaultError> {
    let mut nonce = [0; NONCE_LEN];
    e.fill(&mut nonce)?;
    let mut out = nonce.to_vec();
    out.extend_from_slice(&aead::seal(kek, &nonce, aad, key.as_bytes())?);
    Ok(out)
}

fn unwrap(kek: &Key, aad: &[u8], w: &[u8]) -> Result<Key, VaultError> {
    let (nonce, sealed) = take::<NONCE_LEN>(w)?;
    Key::new(&aead::open(kek, &nonce, aad, sealed)?)
}
