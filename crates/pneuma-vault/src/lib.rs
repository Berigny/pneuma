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
//!
//! Part 2 (step F4.2a) adds the writes:
//!
//! - [`Vault`] is the one ingester over a CER log, a [`Ledger`]: `SqliteLog`
//!   in `store/`, or `MemLog` for tests. [`Vault::init`] and
//!   [`Vault::open`] write each shipped rule set as a rule-set record when
//!   the log does not hold its hash, and sweep orphan blobs at start-up
//!   (sections 7 and 8.5).
//! - [`Vault::write_capture`] writes a [`CaptureBatch`] as one batch: its
//!   blobs, its data keys, one `commit`, `sync_durable` on the log's
//!   write-ahead log, then the receipts; [`Vault::append_events`] appends
//!   events that replace their `prev` only if its heads are their `prev`
//!   (section 8).
//! - Each batch opens at a `received_at` past the last batch's, waiting
//!   for the clock or refusing with `clock-behind` (section 8.3), and
//!   [`FaultPoint::batch`] stops a batch after each [`BatchStep`].
//!
//! Part 2's second half (step F4.2b) adds the reads:
//!
//! - The idempotency map holds each live record's idempotency keys and
//!   keyed witness hash, read from its blob. [`Vault::write_capture`] looks
//!   up a batch's keys before it writes anything and returns
//!   [`Written::Already`] with the original receipts when every blob
//!   record is held; [`Vault::lookup`] does the same for a delivery's keys
//!   before its blobs are sealed. [`Vault::seal_map`] seals the map to a
//!   `pneuma-snapshot/0` file, which an open reads and then rebuilds past
//!   its seq from the blobs (section 9).
//! - [`Vault::facts`] is the log as a pure crate reads it, and
//!   [`Vault::open_blob`] a record's blob with its [`BlobState`]
//!   (section 10).
//! - At open the vault runs CER's inclusion proof against the newest
//!   checkpoint and checks the entries after it along their chain
//!   ([`OpenCheck`]); [`Vault::verify_hit`] then checks one hit with no
//!   proof ([`HitCheck`], section 11).
//! - [`Vault::export`] writes CER's export with each record's codes and the
//!   rule-set records beside it (section 12).
//!
//! Part 3 (F5) appends erasure, recovery, checkpoints and the anchor file,
//! each as sections of the contract and modules of this crate. Step F5.1a
//! adds key-file rotation:
//!
//! - [`Vault::rotate`] changes the vault's key file to the next generation
//!   under a new key-encryption key, with a new snapshot key, writing the
//!   recovery copy of the new key through the [`RecoverySeal`] seam before
//!   the previous key, file and recovery copy are deleted, with a fault
//!   point after each [`Step`] (section 13).
//!
//! Step F5.3 adds checkpoints, the anchor file and export retries:
//!
//! - [`Vault::checkpoint`] writes a CER checkpoint through a `&dyn Signer`
//!   as a batch of its own, past the last batch's time and synced after
//!   its commit (section 14.1).
//! - [`AnchorFile`] was `pneuma-anchor/0`, the newest checkpoint with its
//!   signature line; [`write_anchor_file`] writes it, stopped by
//!   [`FaultPoint::anchor_file`] after each [`AnchorStep`], and a retry
//!   succeeds only on identical bytes; [`check_anchor_file`] checks it against a
//!   log after growth and at equal size ([`AnchorVerdict`], sections 14.2
//!   to 14.4).
//! - [`Vault::export`] run again over an export already written succeeds
//!   only when its bytes are identical (section 14.5).
//!
//! Step F5.1b adds erasure:
//!
//! - [`Vault::erase`] removes a blob record's content in seven steps, each
//!   followed by [`FaultPoint::erasure`] and listed in [`ErasureStep::ALL`]:
//!   its data key, a change of generation, its blob, idempotency rows and
//!   [`Derived`] entries, the map and each derived snapshot sealed again,
//!   the log's writer dropped and opened again, and the [`Tombstone`]
//!   appended. The vault is given back in [`Erased`] (section 15.4).
//! - [`Vault::matching_copies`] lists the record's siblings, witness-joined
//!   records and same-hash copies, which the tombstone names (section
//!   15.2).
//! - A key built from a client event id stays as an erased row, and a
//!   re-delivery keyed by it is [`Written::Erased`] (section 15.5).
//!
//! Step F5.5 adds recovery:
//!
//! - [`seal_recovery`] writes `pneuma-recovery/0`, a generation's
//!   key-encryption key sealed to the recovery public key by X25519 key
//!   agreement and XChaCha20-Poly1305, and [`open_recovery`] opens one
//!   with the [`RecoverySecret`]. [`X25519Seal`] is the vault's own
//!   [`RecoverySeal`]: init writes generation 1's copy with it, and each
//!   change its own, from the public key alone (section 16).
//! - [`restore`] puts the key of the newest copy that opens its key file
//!   into an empty key store, from the recovery secret alone ([`Restored`],
//!   section 16.4).
//!
//! E08-T07 keeps an erasure through a restore:
//!
//! - [`AnchorFile`] is now `pneuma-anchor/1`, which lists every erasure
//!   tombstone its checkpoint covers with the inclusion proof of its entry
//!   ([`AnchorTombstone`]); `pneuma-anchor/0` files are still read
//!   (section 14).
//! - [`Vault::open_with_anchor_file`] compares the log with the file before it
//!   reads anything else, re-applies each erasure the log lacks from the
//!   file's tombstone alone, and writes the tombstone again with an
//!   `erasure-reapplied` event; [`Vault::restore_check`] says what it found,
//!   or that the restore cannot be checked ([`RestoreCheck`], section 17).
//!
//! E08-T99 closes two gaps the F5 milestone review found:
//!
//! - The key file is now `pneuma-keys/1`, which seals the store key's seed,
//!   so a vault restored from the recovery secret signs its checkpoints
//!   ([`Vault::store_signer`], reading 80); `pneuma-keys/0` files are still
//!   read.
//! - [`AnchorFile`] is now `pneuma-anchor/2`, which lists the person's
//!   withdrawals and restores as it lists tombstones, and a restored vault
//!   writes each one its log lacks again ([`ActsAgain`], reading 81);
//!   `pneuma-anchor/1` and `/0` files are still read.

// Every crate but the test-data crate denies float arithmetic
// (foundation 1.2 and 3.2).
#![deny(clippy::float_arithmetic)]

pub mod aead;
mod anchor_file;
mod blob;
mod custody;
mod durable;
mod entropy;
mod erasure;
mod error;
mod gate;
mod hex;
mod hits;
mod idem;
mod key;
mod keyfile;
mod ledger;
mod pieces;
mod reads;
mod reapply;
mod recovery;
mod rotation;
mod store;
mod sweep;
mod vault;

pub use anchor_file::{
    check_anchor_file, write_anchor_file, AnchorFile, AnchorMismatch, AnchorStep, AnchorTombstone,
    AnchorVerdict, ANCHOR_FORMAT, ANCHOR_FORMAT_0, ANCHOR_FORMAT_1, ANCHOR_MEMBERS,
    ANCHOR_MEMBERS_0, ANCHOR_MEMBERS_1, TOMBSTONE_MEMBERS,
};
pub use blob::{
    content_hash, open_blob, seal_blob, witness_hash, BlobId, BlobPlain, IdemKey, SealedBlob,
    BLOB_FORMAT, BLOB_HEADER, BLOB_ID_LEN, IDEM_LEN, PLAIN_MIN, SALT_LEN, WITNESS_LEN,
};
pub use custody::{
    create_keys, open_keys, resume, rotate, BatchStep, FaultPoint, NoFaults, RecoverySeal, Step,
    KEYS, KEYS_NEXT, KEYS_RECOVERY, KEYS_RECOVERY_NEXT,
};
pub use durable::{sync_durable, write_out, Durable, SyncDurable};
pub use entropy::{Entropy, OsEntropy, SeededEntropy};
pub use erasure::{
    Derived, Erased, Erasure, ErasureReason, ErasureStep, Found, Remains, Removed, Tombstone,
};
pub use error::VaultError;
pub use gate::{CLOCK_PAUSE, CLOCK_READS};
pub use hits::OpenCheck;
pub use idem::{open_snapshot, IDEM_FILE, IDEM_ROLE, SNAPSHOT_FORMAT};
pub use key::{Key, KEY_LEN};
pub use keyfile::{
    KeyFile, Role, BODY_MIN, ENTRY_LEN, KEYS_FORMAT, KEYS_FORMAT_0, KEYS_HEADER, RECOVERY_LEN,
    WRAP_LEN,
};
pub use ledger::{Ledger, INIT_LEFTOVERS, STORE_FILES};
pub use pieces::{
    open_pieces, seal_pieces, Opened, PieceReader, PIECES_FORMAT, PIECE_LEN, PIECE_PREFIX_LEN,
};
pub(crate) use pneuma_store::open_for_sync;
pub use reads::{
    BlobDetail, BlobState, ExportInfo, HitCheck, IndexPieces, OpenedBlob, RecordCodes,
    VerifiedBody, EXACT_INDEX_FILE, EXPORT_FILE,
};
pub use reapply::{reapplied_event, ActsAgain, Reapplied, RestoreCheck, Unchecked};
pub use recovery::{
    open_recovery, restore, seal_recovery, RecoverySecret, Restored, X25519Seal, RECOVERY_FILE_LEN,
    RECOVERY_FORMAT, RECOVERY_HEADER,
};
pub use store::{FileKeyStore, KeyStore, MemKeyStore};
pub use vault::{blob_folder, CaptureBatch, RuleRecords, Seams, Vault, Written, BLOBS, STORE};
