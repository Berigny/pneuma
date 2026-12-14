//! Key-file rotation of a vault (contract section 13, step F5.1a): the
//! vault's key file changed to the next generation under a new
//! key-encryption key, with a new snapshot key, through the steps of
//! [`crate::rotate`] and the vault's own seams.

use crate::custody::{rotate, RecoverySeal};
use crate::error::VaultError;
use crate::ledger::Ledger;
use crate::vault::Vault;

impl<L: Ledger> Vault<L> {
    /// The generation of the key file the vault holds.
    pub fn generation(&self) -> u64 {
        self.keys.generation
    }

    /// Change the key file to the next generation (contract section 13.1):
    /// a new key-encryption key and a new snapshot key, the witness, id and
    /// term keys and every data key kept. `keys.next` and the recovery copy
    /// of its key, sealed by `recovery` to the key file's recovery public
    /// key, are written before that key is put in the key store; then the
    /// previous key is deleted and both files renamed into place, with the
    /// vault's fault point after each step. Returns the new generation.
    ///
    /// The log is not written. The map's file, sealed under the previous
    /// snapshot key, no longer opens and is rebuilt at the next start-up
    /// unless the caller seals the map again ([`Vault::seal_map`]). After an
    /// error the caller opens the vault again, as after a crash: the
    /// start-up finishes a change whose new key was put, and leaves one
    /// whose key was not for the next change to overwrite.
    pub fn rotate(&mut self, recovery: &dyn RecoverySeal) -> Result<u64, VaultError> {
        let next = rotate(
            &self.dir,
            self.seams.keys.as_mut(),
            self.seams.entropy.as_mut(),
            self.seams.durable.as_ref(),
            self.seams.faults.as_mut(),
            recovery,
            |_| {},
        )?;
        self.keys = next;
        Ok(self.keys.generation)
    }
}
