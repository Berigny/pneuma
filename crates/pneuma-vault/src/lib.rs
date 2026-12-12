//! The vault of design 6, part 1 (foundation 3.3, `pneuma-vault`, step
//! F4.1): the blob format `pneuma-blob/0`, the key file `pneuma-keys/0`,
//! the key store, the entropy and durability seams, and key custody. The
//! contract is `docs/contracts/vault.md`; the Python reference of its
//! layouts is `tools/ref/vault.py`.
//!
//! - [`aead`] is XChaCha20-Poly1305, the one cipher of both formats.
//! - [`BlobPlain`] is a record's plaintext, [`seal_blob`] seals it under a
//!   fresh data key, and [`open_blob`] opens a blob file (section 3).
//! - [`KeyFile`] holds a generation's keys; [`KeyFile::seal`] and
//!   [`KeyFile::open`] write and read `pneuma-keys/0` (section 4).
//! - [`KeyStore`] keeps each generation's key-encryption key outside the
//!   vault folder: [`MemKeyStore`] and [`FileKeyStore`]. [`Entropy`] is
//!   [`OsEntropy`] or [`SeededEntropy`], and [`Durable`] is the
//!   [`sync_durable`] seam (section 5).
//! - [`create_keys`], [`open_keys`], [`rotate`] and [`resume`] keep custody
//!   of the key file across a change of generation (section 6).
//!
//! Writes, the idempotency map, erasure, recovery, checkpoints, the anchor
//! file and export are later steps (F4.2 and F5); they append sections to
//! the contract and modules to this crate.

// Every crate but the test-data crate denies float arithmetic
// (foundation 1.2 and 3.2).
#![deny(clippy::float_arithmetic)]

pub mod aead;
mod blob;
mod custody;
mod durable;
mod entropy;
mod error;
mod hex;
mod key;
mod keyfile;
mod store;

pub use blob::{
    content_hash, open_blob, seal_blob, witness_hash, BlobId, BlobPlain, IdemKey, SealedBlob,
    BLOB_FORMAT, BLOB_HEADER, BLOB_ID_LEN, IDEM_LEN, PLAIN_MIN, SALT_LEN, WITNESS_LEN,
};
pub use custody::{
    create_keys, open_keys, resume, rotate, FaultPoint, NoFaults, Step, KEYS, KEYS_NEXT,
};
pub use durable::{sync_durable, Durable, SyncDurable};
pub use entropy::{Entropy, OsEntropy, SeededEntropy};
pub use error::VaultError;
pub use key::{Key, KEY_LEN};
pub use keyfile::{
    KeyFile, Role, BODY_MIN, ENTRY_LEN, KEYS_FORMAT, KEYS_HEADER, RECOVERY_LEN, WRAP_LEN,
};
pub use store::{FileKeyStore, KeyStore, MemKeyStore};
