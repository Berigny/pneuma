//! Keys: exactly 32 bytes, cleared when dropped (contract section 2).

use std::fmt;

use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::entropy::Entropy;
use crate::error::VaultError;

/// The length of every key the vault holds, and the shortest it takes.
pub const KEY_LEN: usize = 32;

/// A key: a data key, a named key of the key file, or a key-encryption
/// key. Its bytes are cleared when it is dropped, and never formatted.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct Key([u8; KEY_LEN]);

impl Key {
    /// The key these bytes are: `short-key` below 32 bytes, `long-key`
    /// above.
    pub fn new(bytes: &[u8]) -> Result<Key, VaultError> {
        let array: [u8; KEY_LEN] = bytes.try_into().map_err(|_| {
            if bytes.len() < KEY_LEN {
                VaultError::ShortKey
            } else {
                VaultError::LongKey
            }
        })?;
        Ok(Key(array))
    }

    /// A fresh key of 32 bytes drawn from the entropy.
    pub fn draw(e: &mut dyn Entropy) -> Result<Key, VaultError> {
        let mut key = Key([0; KEY_LEN]);
        e.fill(&mut key.0)?;
        Ok(key)
    }

    /// The key's bytes.
    pub fn as_bytes(&self) -> &[u8; KEY_LEN] {
        &self.0
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key(..)")
    }
}
