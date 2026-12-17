//! E22-T02's keychain: a throwaway keychain file, made as the probe's
//! keychain is ([`crate::keychain`]), that holds a test store key for the
//! store's `Signer` trait and a self-signed code-signing identity for
//! `codesign` ([`crate::codesign`]).
//!
//! The store key is Ed25519, as attestation/0 writes it. Keychain Services
//! makes and holds RSA and elliptic-curve keys (P-256, P-384, P-521) as
//! native keys, but not Ed25519 ones, so the store key cannot be a native
//! keychain key. Its 32-byte seed is held instead as a keychain item, a
//! generic password, and [`KeychainSigner`] reads it from the keychain for
//! each signature and signs in memory.
//!
//! As with the probe's keychain: the folder must be an absolute path; a
//! password of 32 random bytes is drawn for the keychain and held only in
//! memory; Keychain Services is told to show this process no dialog
//! before the keychain is made; only this keychain is named, never the
//! login keychain, the default keychain or the search list; and the items
//! and the file are deleted at the end, pass or fail.

use std::path::{Path, PathBuf};
use std::process::Command;

use pneuma_store::{SeedSigner, Signer, StoreError};
use pneuma_vault::{Key, OsEntropy};
use security_framework::os::macos::keychain::{CreateOptions, SecKeychain};
use security_framework::os::macos::keychain_item::SecKeychainItem;
use zeroize::Zeroizing;

use crate::keychain::{no_dialogs, NOT_FOUND, SECURITY};
use crate::ProbeError;

/// The service of every item this keychain holds.
pub const SERVICE: &str = "pneuma-signing-check";

/// The account of the item that holds the store key's seed.
pub const STORE_ACCOUNT: &str = "store-key";

/// The keychain file's name in its folder.
pub const FILE: &str = "signing.keychain-db";

const HEX: &[u8; 16] = b"0123456789abcdef";

/// The keychain of E22-T02. Dropped without [`SigningKeychain::delete`],
/// it deletes its items and its file all the same.
pub struct SigningKeychain {
    keychain: SecKeychain,
    path: PathBuf,
    password: Zeroizing<String>,
    deleted: bool,
}

impl SigningKeychain {
    /// A new keychain file, [`FILE`] in `folder`, which must be an absolute
    /// path, with a password of 32 random bytes in hex drawn for it.
    pub fn create(folder: &Path) -> Result<SigningKeychain, ProbeError> {
        if !folder.is_absolute() {
            return Err(ProbeError::Relative(folder.to_path_buf()));
        }
        let path = folder.join(FILE);
        if path.exists() {
            return Err(ProbeError::Exists(path));
        }
        no_dialogs()?;
        let password = hex(Key::draw(&mut OsEntropy)?.as_bytes());
        let keychain = CreateOptions::new()
            .password(password.as_str())
            .prompt_user(false)
            .create(&path)?;
        let made = SigningKeychain {
            keychain,
            path,
            password,
            deleted: false,
        };
        if !made.path.is_file() {
            return Err(ProbeError::Unexpected(format!(
                "no keychain file at {}",
                made.path.display()
            )));
        }
        Ok(made)
    }

    /// The keychain file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The keychain, unlocked with its password, so no call on it, and no
    /// tool run on its file, needs to ask for one.
    pub(crate) fn unlocked(&self) -> Result<SecKeychain, ProbeError> {
        let mut keychain = self.keychain.clone();
        keychain.unlock(Some(self.password.as_str()))?;
        Ok(keychain)
    }

    /// The keychain's password, for `/usr/bin/security`, which takes it
    /// only as an argument (`crate::codesign`).
    pub(crate) fn password(&self) -> &str {
        self.password.as_str()
    }

    /// Draw a store key's seed of 32 bytes and hold it in the keychain as
    /// the [`STORE_ACCOUNT`] item. Refused when the item is there already.
    pub fn hold_new_store_key(&self) -> Result<(), ProbeError> {
        let seed = Key::draw(&mut OsEntropy)?;
        self.unlocked()?
            .add_generic_password(SERVICE, STORE_ACCOUNT, seed.as_bytes())?;
        Ok(())
    }

    /// The store key's seed, read from the keychain, cleared when dropped.
    pub fn store_seed(&self) -> Result<Key, ProbeError> {
        let (password, _) = self
            .unlocked()?
            .find_generic_password(SERVICE, STORE_ACCOUNT)?;
        let bytes = Zeroizing::new(password.to_vec());
        Ok(Key::new(&bytes)?)
    }

    /// A signer for the store key the keychain holds.
    pub fn signer(&self) -> Result<KeychainSigner<'_>, ProbeError> {
        let public = seed_signer(&self.store_seed()?)?.public_key();
        Ok(KeychainSigner {
            keychain: self,
            public,
        })
    }

    /// Whether the keychain holds the store key's item.
    pub fn holds_store_key(&self) -> Result<bool, ProbeError> {
        Ok(self.item(STORE_ACCOUNT)?.is_some())
    }

    fn item(&self, account: &str) -> Result<Option<SecKeychainItem>, ProbeError> {
        match self.unlocked()?.find_generic_password(SERVICE, account) {
            Ok((_, item)) => Ok(Some(item)),
            Err(e) if e.code() == NOT_FOUND => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Delete the store key's item, and check that the keychain no longer
    /// finds it.
    pub fn forget_store_key(&self) -> Result<(), ProbeError> {
        if let Some(item) = self.item(STORE_ACCOUNT)? {
            item.delete();
        }
        if self.holds_store_key()? {
            return Err(ProbeError::Unexpected(
                "the store key's item is still in the keychain".into(),
            ));
        }
        Ok(())
    }

    /// Delete the store key's item, then the keychain file, with the
    /// code-signing identity in it, through `security delete-keychain`,
    /// and check that the file is gone.
    pub fn delete(mut self) -> Result<(), ProbeError> {
        self.deleted = true;
        self.remove()
    }

    fn remove(&self) -> Result<(), ProbeError> {
        let mut first = Ok(());
        match self.item(STORE_ACCOUNT) {
            Ok(Some(item)) => item.delete(),
            Ok(None) => {}
            Err(e) => first = Err(e),
        }
        let status = Command::new(SECURITY)
            .arg("delete-keychain")
            .arg(&self.path)
            .status();
        if !matches!(status, Ok(s) if s.success()) {
            first = first.and(Err(ProbeError::Tool("delete-keychain".into())));
        }
        if self.path.exists() {
            // Only when `security delete-keychain` left the check's own file.
            std::fs::remove_file(&self.path)?; // DELETE-OK(the signing check's throwaway keychain)
        }
        first
    }
}

impl Drop for SigningKeychain {
    fn drop(&mut self) {
        if !self.deleted {
            // Best effort on a failed run: the file is in a temporary
            // folder that its owner removes next.
            let _ = self.remove();
        }
    }
}

/// The store's `Signer` over the store key the keychain holds: each
/// signature reads the seed from the keychain, signs with it in memory and
/// drops it. The public key, which is no secret, is read once.
pub struct KeychainSigner<'a> {
    keychain: &'a SigningKeychain,
    public: String,
}

impl Signer for KeychainSigner<'_> {
    fn public_key(&self) -> String {
        self.public.clone()
    }

    fn sign(
        &self,
        object_id: &str,
        purpose: &str,
        signer: &str,
        at: &str,
    ) -> Result<String, StoreError> {
        // A keychain that gives no seed, or another one than the public
        // key names, cannot sign as the store key.
        let seed = self
            .keychain
            .store_seed()
            .map_err(|_| StoreError::StoreKey)?;
        let held = seed_signer(&seed).map_err(|_| StoreError::StoreKey)?;
        if held.public_key() != self.public {
            return Err(StoreError::StoreKey);
        }
        held.sign(object_id, purpose, signer, at)
    }
}

/// The store's seed signer for `seed`.
fn seed_signer(seed: &Key) -> Result<SeedSigner, ProbeError> {
    SeedSigner::from_hex(&hex(seed.as_bytes()))
        .map_err(|e| ProbeError::Unexpected(format!("seed: {}", e.code_str())))
}

/// Bytes as lowercase hex, cleared when dropped.
fn hex(bytes: &[u8]) -> Zeroizing<String> {
    let mut out = Zeroizing::new(String::with_capacity(2 * bytes.len()));
    for b in bytes {
        out.push(char::from(HEX[usize::from(b >> 4)]));
        out.push(char::from(HEX[usize::from(b & 0xf)]));
    }
    out
}
