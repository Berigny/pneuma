//! Recovery (contract section 16, step F5.5; question 7): the recovery
//! copy `pneuma-recovery/0`, a generation's key-encryption key sealed to
//! the recovery public key by X25519 key agreement and
//! XChaCha20-Poly1305; [`X25519Seal`], the vault's own [`RecoverySeal`],
//! which takes the public key only; and [`restore`], which puts the key of
//! the newest copy that opens its key file into an empty key store from the
//! recovery secret alone.

use std::fmt;
use std::path::Path;

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};

use crate::aead::{self, NONCE_LEN, TAG_LEN};
use crate::blob::take;
use crate::custody::{RecoverySeal, KEYS, KEYS_NEXT, KEYS_RECOVERY, KEYS_RECOVERY_NEXT};
use crate::durable::read_if_any;
use crate::entropy::Entropy;
use crate::error::VaultError;
use crate::key::{Key, KEY_LEN};
use crate::keyfile::{KeyFile, RECOVERY_LEN};
use crate::store::KeyStore;

/// The recovery copy's format id.
pub const RECOVERY_FORMAT: &str = "pneuma-recovery/0";

/// The copy's header and AAD: the format id, a zero byte, the generation
/// in eight bytes, big-endian, and the ephemeral public key.
pub const RECOVERY_HEADER: usize = RECOVERY_FORMAT.len() + 1 + 8 + RECOVERY_LEN;

/// A copy's length: the header, the nonce, and the key-encryption key
/// sealed with its tag.
pub const RECOVERY_FILE_LEN: usize = RECOVERY_HEADER + NONCE_LEN + KEY_LEN + TAG_LEN;

/// The recovery secret: an X25519 secret of 32 bytes, whose public key
/// each key file holds. The vault never keeps it; the person does, and it
/// is needed only to restore. Its bytes are cleared when it is dropped and
/// never formatted.
#[derive(Clone)]
pub struct RecoverySecret(StaticSecret);

impl RecoverySecret {
    /// The secret these bytes are: `short-key` below 32 bytes, `long-key`
    /// above.
    pub fn new(bytes: &[u8]) -> Result<RecoverySecret, VaultError> {
        let key = Key::new(bytes)?;
        Ok(RecoverySecret(StaticSecret::from(*key.as_bytes())))
    }

    /// A fresh secret of 32 bytes drawn from the entropy.
    pub fn draw(e: &mut dyn Entropy) -> Result<RecoverySecret, VaultError> {
        let key = Key::draw(e)?;
        Ok(RecoverySecret(StaticSecret::from(*key.as_bytes())))
    }

    /// The recovery public key: the secret times X25519's base point.
    pub fn public(&self) -> [u8; RECOVERY_LEN] {
        PublicKey::from(&self.0).to_bytes()
    }
}

impl fmt::Debug for RecoverySecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RecoverySecret(..)")
    }
}

/// The vault's own recovery seal (foundation 3.3, "Recovery"): a fresh
/// X25519 secret drawn for each copy, agreed with the recovery public key,
/// and the key-encryption key sealed under the agreed key. It holds
/// nothing, and is given the public key only, so a change that seals with
/// it never reads the recovery secret.
#[derive(Clone, Copy, Debug, Default)]
pub struct X25519Seal;

impl RecoverySeal for X25519Seal {
    fn seal(
        &self,
        generation: u64,
        kek: &Key,
        public: &[u8; RECOVERY_LEN],
        e: &mut dyn Entropy,
    ) -> Result<Vec<u8>, VaultError> {
        seal_recovery(generation, kek, public, e)
    }
}

/// The recovery copy of generation `generation`'s key-encryption key,
/// sealed to `public`: an ephemeral secret (32) and the nonce (24) drawn in
/// that order, the ephemeral public key in the header, the wrap key agreed
/// (`low-order-key` when `public` is of small order), and the key sealed
/// under it with the header as AAD.
pub fn seal_recovery(
    generation: u64,
    kek: &Key,
    public: &[u8; RECOVERY_LEN],
    e: &mut dyn Entropy,
) -> Result<Vec<u8>, VaultError> {
    let ephemeral = RecoverySecret::draw(e)?;
    let mut nonce = [0; NONCE_LEN];
    e.fill(&mut nonce)?;
    let mine = ephemeral.public();
    let wrap = wrap_key(&ephemeral, public, &mine, public)?;
    let mut file = header(generation, &mine);
    let sealed = aead::seal(&wrap, &nonce, &file, kek.as_bytes())?;
    file.extend_from_slice(&nonce);
    file.extend_from_slice(&sealed);
    Ok(file)
}

/// The generation and key-encryption key a recovery copy holds, opened
/// with the recovery secret, checking in order: the format id and zero
/// byte (`bad-format`); the length (`bad-layout`); the ephemeral key's
/// order (`low-order-key`); the tag (`open-failed`).
pub fn open_recovery(file: &[u8], secret: &RecoverySecret) -> Result<(u64, Key), VaultError> {
    let rest = file
        .strip_prefix(RECOVERY_FORMAT.as_bytes())
        .and_then(|rest| rest.strip_prefix(&[0]))
        .ok_or(VaultError::BadFormat)?;
    if file.len() != RECOVERY_FILE_LEN {
        return Err(VaultError::BadLayout);
    }
    let (generation, rest) = take::<8>(rest)?;
    let (ephemeral, rest) = take::<RECOVERY_LEN>(rest)?;
    let (nonce, sealed) = take::<NONCE_LEN>(rest)?;
    let wrap = wrap_key(secret, &ephemeral, &ephemeral, &secret.public())?;
    let kek = aead::open(&wrap, &nonce, &file[..RECOVERY_HEADER], sealed)?;
    Ok((u64::from_be_bytes(generation), Key::new(&kek)?))
}

/// The header and AAD.
fn header(generation: u64, ephemeral: &[u8; RECOVERY_LEN]) -> Vec<u8> {
    let mut head = Vec::with_capacity(RECOVERY_HEADER);
    head.extend_from_slice(RECOVERY_FORMAT.as_bytes());
    head.push(0);
    head.extend_from_slice(&generation.to_be_bytes());
    head.extend_from_slice(ephemeral);
    head
}

/// The wrap key: X25519 of `mine` and `theirs`, refused as
/// `low-order-key` when it is all zeros, then HKDF-SHA256 (RFC 5869) of it
/// with the ephemeral and recovery public keys as salt and the format id as
/// info, one block long.
fn wrap_key(
    mine: &RecoverySecret,
    theirs: &[u8; RECOVERY_LEN],
    ephemeral: &[u8; RECOVERY_LEN],
    public: &[u8; RECOVERY_LEN],
) -> Result<Key, VaultError> {
    let shared = mine.0.diffie_hellman(&PublicKey::from(*theirs));
    if !shared.was_contributory() {
        return Err(VaultError::LowOrderKey);
    }
    let mut salt = [0; 2 * RECOVERY_LEN];
    salt[..RECOVERY_LEN].copy_from_slice(ephemeral);
    salt[RECOVERY_LEN..].copy_from_slice(public);
    let prk = hmac(&salt, &[shared.as_bytes()]);
    Key::new(&hmac(&prk, &[RECOVERY_FORMAT.as_bytes(), &[1]]))
}

fn hmac(key: &[u8], parts: &[&[u8]]) -> [u8; 32] {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key)
        .unwrap_or_else(|_| unreachable!("HMAC takes any key length"));
    for part in parts {
        mac.update(part);
    }
    mac.finalize().into_bytes().into()
}

/// What a restore found: the generation whose key it put, and the copy
/// that held it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Restored {
    /// The generation put in the key store.
    pub generation: u64,
    /// The copy it was read from: `keys.recovery.next` during a change
    /// whose copy is written, else `keys.recovery`.
    pub copy: &'static str,
}

/// Restore a vault's key from the recovery secret alone (contract section
/// 16.4): into an empty key store (`exists` otherwise), put the
/// key-encryption key of the first copy, `keys.recovery.next` then
/// `keys.recovery`, that opens under the secret and opens a key file of its
/// generation, `keys.next` or `keys`. The vault folder is only read. With
/// no copy, `missing`; when none opens, the last copy's error. The vault
/// then opens as after any start-up, which finishes a change the copy's key
/// belongs to.
pub fn restore(
    dir: &Path,
    secret: &RecoverySecret,
    into: &mut dyn KeyStore,
) -> Result<Restored, VaultError> {
    if !into.generations()?.is_empty() {
        return Err(VaultError::Exists);
    }
    let mut found = Err(VaultError::Missing);
    for copy in [KEYS_RECOVERY_NEXT, KEYS_RECOVERY] {
        if let Some(file) = read_if_any(&dir.join(copy))? {
            found = opens(dir, &file, secret).map(|got| (copy, got));
            if found.is_ok() {
                break;
            }
        }
    }
    let (copy, (generation, kek)) = found?;
    into.put(generation, kek)?;
    Ok(Restored { generation, copy })
}

/// A copy's generation and key, when the key opens a key file of that
/// generation in the folder: `wrong-generation` when none is of it.
fn opens(dir: &Path, file: &[u8], secret: &RecoverySecret) -> Result<(u64, Key), VaultError> {
    let (generation, kek) = open_recovery(file, secret)?;
    for name in [KEYS_NEXT, KEYS] {
        if let Some(keys) = read_if_any(&dir.join(name))? {
            if KeyFile::generation_of(&keys)? == generation {
                KeyFile::open(&keys, generation, &kek)?;
                return Ok((generation, kek));
            }
        }
    }
    Err(VaultError::WrongGeneration)
}
