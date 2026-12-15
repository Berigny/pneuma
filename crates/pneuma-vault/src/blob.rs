//! The blob format `pneuma-blob/0` (contract section 3): one record's
//! captured bytes, sealed under a data key of its own.

use std::fmt;

use hmac::{Hmac, KeyInit, Mac};
use pneuma_profile::RecordId;
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::aead::{self, NONCE_LEN, TAG_LEN};
use crate::entropy::Entropy;
use crate::error::VaultError;
use crate::hex;
use crate::key::Key;

/// The blob's format id.
pub const BLOB_FORMAT: &str = "pneuma-blob/0";

/// A blob id's length in bytes.
pub const BLOB_ID_LEN: usize = 16;

/// The salt's length in bytes.
pub const SALT_LEN: usize = 32;

/// The keyed witness hash's length in bytes.
pub const WITNESS_LEN: usize = 32;

/// An idempotency key's length in bytes.
pub const IDEM_LEN: usize = 32;

/// The header: the format id, a zero byte, the blob id and the nonce.
pub const BLOB_HEADER: usize = BLOB_FORMAT.len() + 1 + BLOB_ID_LEN + NONCE_LEN;

/// The shortest plaintext: the salt, the witness hash and the count.
pub const PLAIN_MIN: usize = SALT_LEN + WITNESS_LEN + 4;

/// A blob's random id, which names its file. One blob belongs to one
/// record.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlobId([u8; BLOB_ID_LEN]);

impl BlobId {
    /// The id of these bytes.
    pub fn from_bytes(bytes: [u8; BLOB_ID_LEN]) -> BlobId {
        BlobId(bytes)
    }

    /// A fresh id drawn from the entropy.
    pub fn draw(e: &mut dyn Entropy) -> Result<BlobId, VaultError> {
        let mut id = [0; BLOB_ID_LEN];
        e.fill(&mut id)?;
        Ok(BlobId(id))
    }

    /// The id's bytes.
    pub fn as_bytes(&self) -> &[u8; BLOB_ID_LEN] {
        &self.0
    }

    /// The id as 32 lowercase hex digits: the blob's file name.
    pub fn to_hex(&self) -> String {
        hex::encode(&self.0)
    }

    /// The id that 32 lowercase hex digits spell.
    pub fn parse(text: &str) -> Option<BlobId> {
        hex::decode_array(text).map(BlobId)
    }
}

impl fmt::Debug for BlobId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "BlobId({})", self.to_hex())
    }
}

/// An idempotency key: the 32 bytes whose lowercase hex
/// `pneuma_profile::idem_key` gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct IdemKey(pub [u8; IDEM_LEN]);

impl IdemKey {
    /// The key that 64 lowercase hex digits spell, as `idem_key` writes it.
    pub fn parse(text: &str) -> Option<IdemKey> {
        hex::decode_array(text).map(IdemKey)
    }

    /// The key as 64 lowercase hex digits.
    pub fn to_hex(&self) -> String {
        hex::encode(&self.0)
    }
}

/// HMAC-SHA256 under the witness key of the witness bytes before
/// redaction.
pub fn witness_hash(witness_key: &Key, witness: &[u8]) -> [u8; WITNESS_LEN] {
    // HMAC takes a key of any length, so this never refuses one.
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(witness_key.as_bytes())
        .unwrap_or_else(|_| unreachable!("HMAC takes any key length"));
    mac.update(witness);
    mac.finalize().into_bytes().into()
}

/// `content.hash`: `sha256:` and the lowercase hex of the plaintext's
/// SHA-256.
pub fn content_hash(plain: &[u8]) -> String {
    format!("sha256:{}", hex::encode(&Sha256::digest(plain)))
}

/// A blob's plaintext: the salt, the keyed witness hash, the record's
/// idempotency keys and the redacted bytes.
#[derive(Clone, Debug)]
pub struct BlobPlain {
    /// 32 random bytes, so that a guess at the text cannot be confirmed
    /// from `content.hash`.
    pub salt: [u8; SALT_LEN],
    /// The keyed witness hash of the bytes before redaction.
    pub witness: [u8; WITNESS_LEN],
    /// The record's idempotency keys, in the order given.
    pub idem: Vec<IdemKey>,
    /// The redacted bytes.
    pub bytes: Zeroizing<Vec<u8>>,
}

impl BlobPlain {
    /// A plaintext with a fresh salt, the first draw from the entropy.
    pub fn new(
        e: &mut dyn Entropy,
        witness_key: &Key,
        witness: &[u8],
        idem: Vec<IdemKey>,
        redacted: &[u8],
    ) -> Result<BlobPlain, VaultError> {
        let mut salt = [0; SALT_LEN];
        e.fill(&mut salt)?;
        Ok(BlobPlain {
            salt,
            witness: witness_hash(witness_key, witness),
            idem,
            bytes: Zeroizing::new(redacted.to_vec()),
        })
    }

    /// The salt, the witness hash, the count of keys in four bytes,
    /// big-endian, each key, then the redacted bytes.
    pub fn encode(&self) -> Result<Zeroizing<Vec<u8>>, VaultError> {
        let count = u32::try_from(self.idem.len()).map_err(|_| VaultError::BadLayout)?;
        let mut out = Zeroizing::new(Vec::with_capacity(
            PLAIN_MIN + self.idem.len() * IDEM_LEN + self.bytes.len(),
        ));
        out.extend_from_slice(&self.salt);
        out.extend_from_slice(&self.witness);
        out.extend_from_slice(&count.to_be_bytes());
        for key in &self.idem {
            out.extend_from_slice(&key.0);
        }
        out.extend_from_slice(&self.bytes);
        Ok(out)
    }

    /// The plaintext these bytes encode, or `bad-layout` when they are
    /// shorter than 68 bytes or their count runs past their end.
    pub fn decode(plain: &[u8]) -> Result<BlobPlain, VaultError> {
        let (salt, rest) = take::<SALT_LEN>(plain)?;
        let (witness, rest) = take::<WITNESS_LEN>(rest)?;
        let (count, mut rest) = take::<4>(rest)?;
        let mut idem = Vec::new();
        for _ in 0..u32::from_be_bytes(count) {
            let (key, after) = take::<IDEM_LEN>(rest)?;
            idem.push(IdemKey(key));
            rest = after;
        }
        Ok(BlobPlain {
            salt,
            witness,
            idem,
            bytes: Zeroizing::new(rest.to_vec()),
        })
    }

    /// `content.hash` of this plaintext.
    pub fn content_hash(&self) -> Result<String, VaultError> {
        Ok(content_hash(&self.encode()?))
    }
}

/// The first N bytes as an array and the rest, or `bad-layout`.
pub(crate) fn take<const N: usize>(b: &[u8]) -> Result<([u8; N], &[u8]), VaultError> {
    let (head, rest) = b.split_first_chunk::<N>().ok_or(VaultError::BadLayout)?;
    Ok((*head, rest))
}

/// A sealed blob: its id, its fresh data key and the file's bytes.
#[derive(Debug)]
pub struct SealedBlob {
    /// The blob's id.
    pub id: BlobId,
    /// The record's data key, for the key file.
    pub key: Key,
    /// The file's bytes.
    pub file: Vec<u8>,
}

/// The AAD: the format id, a zero byte, the blob id and the record id's
/// 71 ASCII bytes.
fn blob_aad(id: &BlobId, record: &RecordId) -> Vec<u8> {
    let mut aad = Vec::with_capacity(BLOB_FORMAT.len() + 1 + BLOB_ID_LEN + 71);
    aad.extend_from_slice(BLOB_FORMAT.as_bytes());
    aad.push(0);
    aad.extend_from_slice(&id.0);
    aad.extend_from_slice(record.as_str().as_bytes());
    aad
}

/// Seal a record's plaintext: a fresh blob id, data key and nonce, drawn in
/// that order, then the file: the format id, a zero byte, the blob id, the
/// nonce and the sealed plaintext.
pub fn seal_blob(
    e: &mut dyn Entropy,
    plain: &BlobPlain,
    record: &RecordId,
) -> Result<SealedBlob, VaultError> {
    let id = BlobId::draw(e)?;
    let key = Key::draw(e)?;
    let mut nonce = [0; NONCE_LEN];
    e.fill(&mut nonce)?;
    let sealed = aead::seal(&key, &nonce, &blob_aad(&id, record), &plain.encode()?)?;
    let mut file = Vec::with_capacity(BLOB_HEADER + sealed.len());
    file.extend_from_slice(BLOB_FORMAT.as_bytes());
    file.push(0);
    file.extend_from_slice(&id.0);
    file.extend_from_slice(&nonce);
    file.extend_from_slice(&sealed);
    Ok(SealedBlob { id, key, file })
}

/// Open a blob file, checking in order: the format id (`bad-format`), the
/// length (`bad-layout`), the blob id (`wrong-blob`), the tag under the
/// data key, blob id and record id (`open-failed`), then the plaintext's
/// layout (`bad-layout`).
pub fn open_blob(
    file: &[u8],
    id: &BlobId,
    record: &RecordId,
    key: &Key,
) -> Result<BlobPlain, VaultError> {
    let rest = file
        .strip_prefix(BLOB_FORMAT.as_bytes())
        .and_then(|rest| rest.strip_prefix(&[0]))
        .ok_or(VaultError::BadFormat)?;
    if rest.len() < BLOB_ID_LEN + NONCE_LEN + TAG_LEN {
        return Err(VaultError::BadLayout);
    }
    let (found, rest) = take::<BLOB_ID_LEN>(rest)?;
    if found != id.0 {
        return Err(VaultError::WrongBlob);
    }
    let (nonce, sealed) = take::<NONCE_LEN>(rest)?;
    let plain = aead::open(key, &nonce, &blob_aad(id, record), sealed)?;
    BlobPlain::decode(&plain)
}
