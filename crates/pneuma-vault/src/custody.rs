//! Key custody (contract sections 6 and 13): the key file `keys` in the
//! vault folder, its key-encryption key in the key store, the recovery copy
//! of that key in `keys.recovery`, and the change from one generation to the
//! next, during which the previous key still opens its file and no more than
//! two generations, or two recovery copies, exist.

use std::collections::BTreeMap;
use std::path::Path;
use std::{fs, io};

use crate::anchor_file::AnchorStep;
use crate::blob::BlobId;
use crate::durable::{read_if_any, rename, write_file, Durable};
use crate::entropy::Entropy;
use crate::erasure::ErasureStep;
use crate::error::VaultError;
use crate::key::Key;
use crate::keyfile::{KeyFile, RECOVERY_LEN};
use crate::recovery::X25519Seal;
use crate::store::KeyStore;

/// The key file's name in the vault folder.
pub const KEYS: &str = "keys";

/// The next generation's key file, while a change is under way.
pub const KEYS_NEXT: &str = "keys.next";

/// The recovery copy of the current generation's key-encryption key.
pub const KEYS_RECOVERY: &str = "keys.recovery";

/// The recovery copy of the next generation's key-encryption key, while a
/// change is under way.
pub const KEYS_RECOVERY_NEXT: &str = "keys.recovery.next";

/// The steps of a change of generation, in order. A fault point stops after
/// any of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The next generation's key file is written as `keys.next`.
    NextWritten,
    /// Its key-encryption key, sealed to the recovery public key, is
    /// written as `keys.recovery.next`.
    RecoveryWritten,
    /// Its key-encryption key is in the key store, beside the previous one.
    KekPut,
    /// The previous generation's key is deleted: the change has ended.
    OldDeleted,
    /// `keys.recovery.next` is renamed over `keys.recovery`, which held the
    /// previous generation's recovery copy.
    RecoveryRenamed,
    /// `keys.next` is renamed over `keys`.
    Renamed,
}

impl Step {
    /// The steps, in order.
    pub const ALL: [Step; 6] = [
        Step::NextWritten,
        Step::RecoveryWritten,
        Step::KekPut,
        Step::OldDeleted,
        Step::RecoveryRenamed,
        Step::Renamed,
    ];
}

/// The seam that seals a generation's key-encryption key to the recovery
/// public key: what `keys.recovery` holds (foundation 3.3, "Recovery").
/// A change writes the copy and orders it; [`crate::X25519Seal`] is the
/// vault's own, whose layout is `pneuma-recovery/0` (contract section 16).
/// It is given the public key only, so a change never reads the secret.
pub trait RecoverySeal {
    /// The recovery copy of `kek`, generation `generation`'s key, sealed to
    /// `public`, drawing what it needs from `e`.
    fn seal(
        &self,
        generation: u64,
        kek: &Key,
        public: &[u8; RECOVERY_LEN],
        e: &mut dyn Entropy,
    ) -> Result<Vec<u8>, VaultError>;
}

/// The steps of a write batch, in order (contract section 8). A fault
/// point stops after any of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchStep {
    /// One of the batch's blobs is written in its record's folder and
    /// handed to the drive; called after each.
    BlobWritten,
    /// The batch's blobs, their folders and `blobs/` are handed to the
    /// drive, and the key file holds the batch's data keys, all durable.
    KeysWritten,
    /// CER has committed the batch.
    Committed,
    /// `store/log.db-wal` is synced: the receipts are about to be
    /// returned.
    Synced,
}

impl BatchStep {
    /// The steps, in order.
    pub const ALL: [BatchStep; 4] = [
        BatchStep::BlobWritten,
        BatchStep::KeysWritten,
        BatchStep::Committed,
        BatchStep::Synced,
    ];
}

/// The seam tests use to stop a change, a batch, a write of the anchor file
/// or an erasure after a step, as a crash would.
pub trait FaultPoint {
    /// Called after each step of a change; an error stops the change there.
    fn at(&mut self, step: Step) -> Result<(), VaultError>;

    /// Called after each step of a write batch; an error stops the batch
    /// there. No fault by default.
    fn batch(&mut self, _step: BatchStep) -> Result<(), VaultError> {
        Ok(())
    }

    /// Called after each step of a write of the anchor file; an error
    /// stops the write there. No fault by default.
    fn anchor_file(&mut self, _step: AnchorStep) -> Result<(), VaultError> {
        Ok(())
    }

    /// Called after each step of an erasure; an error stops the erasure
    /// there. No fault by default.
    fn erasure(&mut self, _step: ErasureStep) -> Result<(), VaultError> {
        Ok(())
    }
}

/// No faults: every change runs to its end.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoFaults;

impl FaultPoint for NoFaults {
    fn at(&mut self, _step: Step) -> Result<(), VaultError> {
        Ok(())
    }
}

/// Create generation 1: draw its key-encryption key, then the key file's
/// keys, write `keys`, sealing the store key's seed `seed` as
/// `pneuma-keys/1` (reading 80), and the key's recovery copy
/// `keys.recovery`, then put the key-encryption key in the store.
/// `exists` when the store holds a generation or the folder a key file.
pub fn create_keys(
    dir: &Path,
    store: &mut dyn KeyStore,
    e: &mut dyn Entropy,
    d: &dyn Durable,
    recovery: [u8; RECOVERY_LEN],
    seed: &Key,
) -> Result<KeyFile, VaultError> {
    if !store.generations()?.is_empty()
        || read_if_any(&dir.join(KEYS))?.is_some()
        || read_if_any(&dir.join(KEYS_NEXT))?.is_some()
    {
        return Err(VaultError::Exists);
    }
    write_new_keys(dir, store, e, d, recovery, seed.clone())
}

/// Draw generation 1's KEK and keys, seal `keys` and the KEK's recovery
/// copy with the vault's own seal, then write `keys` and `keys.recovery`
/// over whatever is there and put the KEK: [`create_keys`] once it has
/// checked, and `init` over a key file whose KEK an init cut short never
/// put (contract sections 7 and 16.3), with the store key's seed it seals
/// (reading 80). A recovery key of small order is refused
/// (`low-order-key`) before any file is written.
pub(crate) fn write_new_keys(
    dir: &Path,
    store: &mut dyn KeyStore,
    e: &mut dyn Entropy,
    d: &dyn Durable,
    recovery: [u8; RECOVERY_LEN],
    seed: Key,
) -> Result<KeyFile, VaultError> {
    let kek = Key::draw(e)?;
    let mut keys = KeyFile::create(e, recovery)?;
    keys.store = Some(seed);
    let file = keys.seal(&kek, e)?;
    let copy = X25519Seal.seal(keys.generation, &kek, &keys.recovery, e)?;
    write_file(dir, KEYS, &file, d)?;
    write_file(dir, KEYS_RECOVERY, &copy, d)?;
    store.put(keys.generation, kek)?;
    Ok(keys)
}

/// Open the key file of the store's newest generation: `keys.next` if a
/// change has put its key, otherwise `keys`. `missing` when there is no key
/// file, `wrong-generation` when neither is of that generation.
pub fn open_keys(dir: &Path, store: &dyn KeyStore) -> Result<KeyFile, VaultError> {
    let (generation, kek) = store.current()?;
    let mut found = false;
    for name in [KEYS_NEXT, KEYS] {
        if let Some(file) = read_if_any(&dir.join(name))? {
            if KeyFile::generation_of(&file)? == generation {
                return KeyFile::open(&file, generation, &kek);
            }
            found = true;
        }
    }
    Err(if found {
        VaultError::WrongGeneration
    } else {
        VaultError::Missing
    })
}

/// Finish a change that a crash cut short. Authenticate the newest file
/// before retiring a previous key or promoting `keys.next`. Promote the
/// recovery copy first when it still has its staging name. Unregistered
/// staging stays in place until the active file changes.
pub fn resume(dir: &Path, store: &mut dyn KeyStore, d: &dyn Durable) -> Result<(), VaultError> {
    let held = store.generations()?;
    let next = dir.join(KEYS_NEXT);
    let promote = match read_if_any(&next)? {
        Some(file) => {
            let staged = KeyFile::generation_of(&file)?;
            let (generation, kek) = store.current()?;
            if staged == generation {
                KeyFile::open(&file, generation, &kek)?;
            }
            staged == generation
        }
        None => false,
    };
    if let [previous, _] = held[..] {
        if !promote {
            open_keys(dir, store)?;
        }
        store.delete(previous)?;
    }
    if promote {
        let copy = dir.join(KEYS_RECOVERY_NEXT);
        if read_if_any(&copy)?.is_some() {
            rename(dir, &copy, &dir.join(KEYS_RECOVERY), d)?;
        }
        rename(dir, &next, &dir.join(KEYS), d)?;
    }
    Ok(())
}

/// Change to the next generation (contract sections 6.1 and 13.1): finish
/// any cut change, open the current key file, draw a new key-encryption
/// key, then the next generation's snapshot key, let `edit` change its data
/// keys (as an erasure removes one), and take the steps of [`Step`] in
/// order, calling `faults` after each: the next key file and the recovery
/// copy of its key are written before that key is put, and both before the
/// previous key, file and recovery copy are deleted. Until the previous key
/// is deleted it still opens `keys`, and the store never holds more than
/// two generations, nor the folder two key files or two recovery copies.
pub fn rotate(
    dir: &Path,
    store: &mut dyn KeyStore,
    e: &mut dyn Entropy,
    d: &dyn Durable,
    faults: &mut dyn FaultPoint,
    recovery: &dyn RecoverySeal,
    edit: impl FnOnce(&mut BTreeMap<BlobId, Key>),
) -> Result<KeyFile, VaultError> {
    resume(dir, store, d)?;
    let current = open_keys(dir, store)?;
    let kek = Key::draw(e)?;
    let mut next = current.next(e)?;
    edit(&mut next.data);
    write_file(dir, KEYS_NEXT, &next.seal(&kek, e)?, d)?;
    faults.at(Step::NextWritten)?;
    let copy = recovery.seal(next.generation, &kek, &next.recovery, e)?;
    write_file(dir, KEYS_RECOVERY_NEXT, &copy, d)?;
    faults.at(Step::RecoveryWritten)?;
    store.put(next.generation, kek)?;
    faults.at(Step::KekPut)?;
    store.delete(current.generation)?;
    faults.at(Step::OldDeleted)?;
    rename(
        dir,
        &dir.join(KEYS_RECOVERY_NEXT),
        &dir.join(KEYS_RECOVERY),
        d,
    )?;
    faults.at(Step::RecoveryRenamed)?;
    rename(dir, &dir.join(KEYS_NEXT), &dir.join(KEYS), d)?;
    faults.at(Step::Renamed)?;
    Ok(next)
}

/// Write `keys` again at its own generation, as a batch adds data keys or
/// the start-up sweep drops an orphan's: sealed under the store's key of
/// that generation, which must be its newest (`wrong-generation`).
pub(crate) fn rewrite_keys(
    dir: &Path,
    keys: &KeyFile,
    store: &dyn KeyStore,
    e: &mut dyn Entropy,
    d: &dyn Durable,
) -> Result<(), VaultError> {
    let (generation, kek) = store.current()?;
    if generation != keys.generation {
        return Err(VaultError::WrongGeneration);
    }
    retire_staged(dir, generation, d)?;
    write_file(dir, KEYS, &keys.seal(&kek, e)?, d)
}

/// Retire an unregistered recovery pair before changing the active file.
/// The staged key file remains until the copy's removal is synced. If that
/// sync refuses, a retry still sees the staged key file and repeats the
/// sync even when the copy's name is gone.
fn retire_staged(dir: &Path, generation: u64, d: &dyn Durable) -> Result<(), VaultError> {
    let Some(file) = read_if_any(&dir.join(KEYS_NEXT))? else {
        return Ok(());
    };
    if KeyFile::generation_of(&file)? == generation {
        return Err(VaultError::WrongGeneration);
    }
    let folder = crate::open_for_sync(dir)?;
    for name in [KEYS_RECOVERY_NEXT, KEYS_NEXT] {
        let removed = fs::remove_file(dir.join(name)); // DELETE-OK(custody: retires unregistered staging)
        match removed {
            Ok(()) => {}
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err.into()),
        }
        d.sync(&folder, dir)?;
    }
    Ok(())
}
