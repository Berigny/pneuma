//! The entropy seam (contract section 2): the system's randomness, or a
//! seeded stream that the vectors and tests draw from.

use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::error::VaultError;

/// Where salts, ids, keys and nonces come from.
pub trait Entropy {
    /// Fill `buf` with fresh bytes, or `entropy` if the source failed.
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), VaultError>;
}

/// The system's randomness, through `getrandom`.
#[derive(Clone, Copy, Debug, Default)]
pub struct OsEntropy;

impl Entropy for OsEntropy {
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), VaultError> {
        getrandom::fill(buf).map_err(|_| VaultError::Entropy)
    }
}

/// The seeded stream: block i is SHA-256 of the seed and i as eight bytes,
/// big-endian, from i = 0, and draws take its bytes in order. For vectors
/// and tests only: anyone with the seed has every key it gives.
#[derive(Clone, Debug)]
pub struct SeededEntropy {
    seed: Zeroizing<Vec<u8>>,
    counter: u64,
    block: Zeroizing<[u8; 32]>,
    used: usize,
}

impl SeededEntropy {
    /// The stream of this seed, from its first byte.
    pub fn new(seed: &[u8]) -> SeededEntropy {
        SeededEntropy {
            seed: Zeroizing::new(seed.to_vec()),
            counter: 0,
            block: Zeroizing::new([0; 32]),
            used: 32,
        }
    }
}

impl Entropy for SeededEntropy {
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), VaultError> {
        for byte in buf.iter_mut() {
            if self.used == 32 {
                let mut h = Sha256::new();
                h.update(self.seed.as_slice());
                h.update(self.counter.to_be_bytes());
                self.block.copy_from_slice(&h.finalize());
                self.counter += 1;
                self.used = 0;
            }
            *byte = self.block[self.used];
            self.used += 1;
        }
        Ok(())
    }
}
