//! The probe's keychain: a throwaway keychain file the probe makes in a
//! folder it is given, locked by a synthetic password drawn for the run
//! and held only in memory, and deleted at the end, pass or fail.
//!
//! Only the file-based calls of `security_framework::os::macos` are used,
//! each on this keychain alone: the person's login keychain, the default
//! keychain and the search list are never named, read or changed. Before
//! the keychain is made, Keychain Services is told to show no dialog for
//! the rest of the process, so a call that would ask the person for
//! anything fails instead.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use pneuma_vault::{Key, OsEntropy, RecoverySecret, RECOVERY_LEN};
use security_framework::os::macos::keychain::{
    CreateOptions, KeychainUserInteractionLock, SecKeychain,
};
use security_framework::os::macos::keychain_item::SecKeychainItem;
use zeroize::Zeroizing;

use crate::ProbeError;

/// The service of every item the probe makes.
pub const SERVICE: &str = "pneuma-keychain-probe";

/// The account of the item that holds the recovery key.
pub const RECOVERY_ACCOUNT: &str = "recovery-key";

/// The account of the item that marks the key shown (`screen`).
pub const SHOWN_ACCOUNT: &str = "recovery-key-shown";

/// The keychain file's name in its folder.
pub const FILE: &str = "probe.keychain-db";

/// Keychain Services' `errSecItemNotFound`.
pub const NOT_FOUND: i32 = -25300;

/// Keychain Services' `errSecDuplicateItem`.
pub const DUPLICATE: i32 = -25299;

/// The system's keychain tool, named by its full path.
pub const SECURITY: &str = "/usr/bin/security";

/// Held for the rest of the process once set: Keychain Services shows no
/// dialog to this process.
static NO_DIALOGS: OnceLock<Result<KeychainUserInteractionLock, i32>> = OnceLock::new();

/// Tell Keychain Services to show this process no dialog from now on, and
/// check that it says so.
pub fn no_dialogs() -> Result<(), ProbeError> {
    let set =
        NO_DIALOGS.get_or_init(|| SecKeychain::disable_user_interaction().map_err(|e| e.code()));
    if let Err(code) = set {
        return Err(ProbeError::Keychain(*code));
    }
    if SecKeychain::user_interaction_allowed()? {
        return Err(ProbeError::DialogsAllowed);
    }
    Ok(())
}

/// The probe's throwaway keychain. Dropped without [`ProbeKeychain::delete`],
/// it deletes its items and its file all the same.
pub struct ProbeKeychain {
    keychain: SecKeychain,
    path: PathBuf,
    password: Zeroizing<String>,
    deleted: bool,
}

impl ProbeKeychain {
    /// A new keychain file, [`FILE`] in `folder`, which must be an absolute
    /// path, with a password of 32 random bytes in hex drawn for it.
    pub fn create(folder: &Path) -> Result<ProbeKeychain, ProbeError> {
        if !folder.is_absolute() {
            return Err(ProbeError::Relative(folder.to_path_buf()));
        }
        let path = folder.join(FILE);
        if path.exists() {
            return Err(ProbeError::Exists(path));
        }
        no_dialogs()?;
        let password = synthetic_password()?;
        let keychain = CreateOptions::new()
            .password(password.as_str())
            .prompt_user(false)
            .create(&path)?;
        let made = ProbeKeychain {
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

    /// The keychain, unlocked with its password, so no call on it needs to
    /// ask for one.
    fn unlocked(&self) -> Result<SecKeychain, ProbeError> {
        let mut keychain = self.keychain.clone();
        keychain.unlock(Some(self.password.as_str()))?;
        Ok(keychain)
    }

    /// Draw a recovery secret of 32 bytes, hold it in the keychain as the
    /// [`RECOVERY_ACCOUNT`] item, and return its public key, which is all
    /// the vault is given. The secret's bytes are cleared from memory
    /// here; the keychain is the only place that keeps them. Refused when
    /// the item is there already.
    pub fn hold_new_recovery_key(&self) -> Result<[u8; RECOVERY_LEN], ProbeError> {
        let secret = Key::draw(&mut OsEntropy)?;
        let public = RecoverySecret::new(secret.as_bytes())?.public();
        self.unlocked()?
            .add_generic_password(SERVICE, RECOVERY_ACCOUNT, secret.as_bytes())?;
        Ok(public)
    }

    /// The recovery key's bytes, read from the keychain, cleared when
    /// dropped.
    pub fn recovery_bytes(&self) -> Result<Zeroizing<Vec<u8>>, ProbeError> {
        let (password, _) = self
            .unlocked()?
            .find_generic_password(SERVICE, RECOVERY_ACCOUNT)?;
        Ok(Zeroizing::new(password.to_vec()))
    }

    /// The recovery secret, from the keychain alone.
    pub fn recovery_secret(&self) -> Result<RecoverySecret, ProbeError> {
        Ok(RecoverySecret::new(&self.recovery_bytes()?)?)
    }

    /// Mark the key shown by adding the [`SHOWN_ACCOUNT`] item: true when
    /// this call added it, false when it was there already. Keychain
    /// Services refuses a second item of the same service and account, so
    /// only one call can ever return true.
    pub fn mark_shown(&self) -> Result<bool, ProbeError> {
        match self
            .unlocked()?
            .add_generic_password(SERVICE, SHOWN_ACCOUNT, b"shown")
        {
            Ok(()) => Ok(true),
            Err(e) if e.code() == DUPLICATE => Ok(false),
            Err(e) => Err(e.into()),
        }
    }

    /// Whether the keychain holds the item of `account`.
    pub fn holds(&self, account: &str) -> Result<bool, ProbeError> {
        match self.unlocked()?.find_generic_password(SERVICE, account) {
            Ok(_) => Ok(true),
            Err(e) if e.code() == NOT_FOUND => Ok(false),
            Err(e) => Err(e.into()),
        }
    }

    /// The item of `account`, if the keychain holds it.
    fn item(&self, account: &str) -> Result<Option<SecKeychainItem>, ProbeError> {
        match self.unlocked()?.find_generic_password(SERVICE, account) {
            Ok((_, item)) => Ok(Some(item)),
            Err(e) if e.code() == NOT_FOUND => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Delete the recovery key's item, and check that the keychain no
    /// longer finds it.
    pub fn forget_recovery_key(&self) -> Result<(), ProbeError> {
        if let Some(item) = self.item(RECOVERY_ACCOUNT)? {
            item.delete();
        }
        if self.holds(RECOVERY_ACCOUNT)? {
            return Err(ProbeError::Unexpected(
                "the recovery key's item is still in the keychain".into(),
            ));
        }
        Ok(())
    }

    /// Delete every item the probe made, then the keychain file through
    /// `security delete-keychain`, and check that the file is gone.
    pub fn delete(mut self) -> Result<(), ProbeError> {
        self.deleted = true;
        self.remove()
    }

    fn remove(&self) -> Result<(), ProbeError> {
        let mut first = Ok(());
        for account in [RECOVERY_ACCOUNT, SHOWN_ACCOUNT] {
            match self.item(account) {
                Ok(Some(item)) => item.delete(),
                Ok(None) => {}
                Err(e) => first = first.and(Err(e)),
            }
        }
        let status = Command::new(SECURITY)
            .arg("delete-keychain")
            .arg(&self.path)
            .status();
        if !matches!(status, Ok(s) if s.success()) {
            first = first.and(Err(ProbeError::Tool("delete-keychain".into())));
        }
        if self.path.exists() {
            // Only when `security delete-keychain` left the probe's own file.
            std::fs::remove_file(&self.path)?; // DELETE-OK(the probe's throwaway keychain)
        }
        first
    }
}

impl Drop for ProbeKeychain {
    fn drop(&mut self) {
        if !self.deleted {
            // Best effort on a failed run: the file is in a temporary
            // folder that its owner removes next.
            let _ = self.remove();
        }
    }
}

/// A password of 32 random bytes as 64 hex digits, made for one keychain.
fn synthetic_password() -> Result<Zeroizing<String>, ProbeError> {
    let bytes = Key::draw(&mut OsEntropy)?;
    let mut out = Zeroizing::new(String::with_capacity(64));
    for b in bytes.as_bytes() {
        out.push(char::from(HEX[usize::from(b >> 4)]));
        out.push(char::from(HEX[usize::from(b & 0xf)]));
    }
    Ok(out)
}

const HEX: &[u8; 16] = b"0123456789abcdef";

/// The person's keychain search list and default keychain, as
/// `security list-keychains -d user` and `security default-keychain -d
/// user` print them: read, never changed, so a test can check that the
/// probe left them as they were.
pub fn user_keychains() -> Result<String, ProbeError> {
    let mut out = String::new();
    for what in ["list-keychains", "default-keychain"] {
        let run = Command::new(SECURITY).args([what, "-d", "user"]).output()?;
        if !run.status.success() {
            return Err(ProbeError::Tool(what.into()));
        }
        out.push_str(&String::from_utf8_lossy(&run.stdout));
    }
    Ok(out)
}
