//! The crate's one error type, with stable kebab-case codes (foundation
//! 4.7). A message carries a code and, for a file error, the kind of the
//! system's error, and for CER's refusal its code; never a key, a path's
//! contents or a blob's bytes.

use std::io;

/// Why the vault refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum VaultError {
    /// A key shorter than 32 bytes.
    #[error("short-key")]
    ShortKey,
    /// A key longer than 32 bytes.
    #[error("long-key")]
    LongKey,
    /// A file that does not begin with its format id and a zero byte.
    #[error("bad-format")]
    BadFormat,
    /// A file or plaintext whose lengths do not fit its layout.
    #[error("bad-layout")]
    BadLayout,
    /// A tag that does not match: a wrong key, nonce or AAD, or altered
    /// bytes.
    #[error("open-failed")]
    OpenFailed,
    /// A blob file whose header names another blob id.
    #[error("wrong-blob")]
    WrongBlob,
    /// A key file of another generation than the one asked for, or no key
    /// file of the store's newest generation.
    #[error("wrong-generation")]
    WrongGeneration,
    /// A generation after the largest a key file can hold.
    #[error("generation-overflow")]
    GenerationOverflow,
    /// A key store that holds no generation.
    #[error("no-generation")]
    NoGeneration,
    /// A key put into a store that already holds two generations.
    #[error("third-generation")]
    ThirdGeneration,
    /// A key put at a generation not after the store's newest.
    #[error("stale-generation")]
    StaleGeneration,
    /// A delete of the store's newest generation.
    #[error("delete-newest")]
    DeleteNewest,
    /// A file key store inside a backup path.
    #[error("under-backup")]
    UnderBackup,
    /// Keys created where a key file or a key already exists.
    #[error("exists")]
    Exists,
    /// No key file where one is needed.
    #[error("missing")]
    Missing,
    /// The system's randomness failed.
    #[error("entropy")]
    Entropy,
    /// A file operation failed, with the system's kind of error.
    #[error("io: {0:?}")]
    Io(io::ErrorKind),
    /// The clock stayed at or before the last batch's `received_at` for
    /// every reading the vault waits for.
    #[error("clock-behind")]
    ClockBehind,
    /// A retry found a blob already written for its record with other
    /// bytes, or another blob in its record's folder.
    #[error("blob-differs")]
    BlobDiffers,
    /// A batch's blob whose record is not in the batch or whose plaintext
    /// is not its record's content, or a blob record with no blob.
    #[error("blob-mismatch")]
    BlobMismatch,
    /// A record the profile refuses, or a rule-set record that is not one.
    #[error("record")]
    Record,
    /// A file in `store/` that CER does not write.
    #[error("foreign-file")]
    ForeignFile,
    /// CER refused, with its code: `S_STALE_HEADS` among them.
    #[error("store: {0}")]
    Store(&'static str),
    /// A capture whose blob records are held already, by their
    /// idempotency keys, for some and not for others.
    #[error("partly-held")]
    PartlyHeld,
    /// A record id the log holds no object of, or, for a blob, no blob
    /// record of.
    #[error("unknown-record")]
    UnknownRecord,
    /// An export's code that is not a canonical decimal below 2^1024, with
    /// an empty name, or of a record the log does not hold.
    #[error("bad-code")]
    BadCode,
    /// An anchor file asked of a log that holds no checkpoint.
    #[error("no-checkpoint")]
    NoCheckpoint,
    /// An erasure of a record a tombstone already names.
    #[error("already-erased")]
    AlreadyErased,
    /// A key an erasure was asked to keep that is not the record's: the
    /// map names another record by it, or the record's blob holds other
    /// keys.
    #[error("wrong-key")]
    WrongKey,
    /// A derived store whose role is not a name the vault folder can give
    /// its snapshot: not a short lowercase name, one of the vault's own,
    /// or another store's.
    #[error("bad-role")]
    BadRole,
    /// A recovery public key, or a recovery copy's ephemeral key, of small
    /// order: X25519 with it agrees all zeros, a key anyone can compute.
    #[error("low-order-key")]
    LowOrderKey,
    /// The vault's checked log cannot supply an index.
    #[error("damaged-log")]
    DamagedLog,
}

impl VaultError {
    /// One error of each code, in the contract's order ("Conformance").
    pub const ALL: [VaultError; 32] = [
        VaultError::ShortKey,
        VaultError::LongKey,
        VaultError::BadFormat,
        VaultError::BadLayout,
        VaultError::OpenFailed,
        VaultError::WrongBlob,
        VaultError::WrongGeneration,
        VaultError::GenerationOverflow,
        VaultError::NoGeneration,
        VaultError::ThirdGeneration,
        VaultError::StaleGeneration,
        VaultError::DeleteNewest,
        VaultError::UnderBackup,
        VaultError::Exists,
        VaultError::Missing,
        VaultError::Entropy,
        VaultError::Io(io::ErrorKind::Other),
        VaultError::ClockBehind,
        VaultError::BlobDiffers,
        VaultError::BlobMismatch,
        VaultError::Record,
        VaultError::ForeignFile,
        VaultError::Store("S_IO"),
        VaultError::PartlyHeld,
        VaultError::UnknownRecord,
        VaultError::BadCode,
        VaultError::NoCheckpoint,
        VaultError::AlreadyErased,
        VaultError::WrongKey,
        VaultError::BadRole,
        VaultError::LowOrderKey,
        VaultError::DamagedLog,
    ];

    /// The stable code.
    pub fn code(&self) -> &'static str {
        match self {
            VaultError::ShortKey => "short-key",
            VaultError::LongKey => "long-key",
            VaultError::BadFormat => "bad-format",
            VaultError::BadLayout => "bad-layout",
            VaultError::OpenFailed => "open-failed",
            VaultError::WrongBlob => "wrong-blob",
            VaultError::WrongGeneration => "wrong-generation",
            VaultError::GenerationOverflow => "generation-overflow",
            VaultError::NoGeneration => "no-generation",
            VaultError::ThirdGeneration => "third-generation",
            VaultError::StaleGeneration => "stale-generation",
            VaultError::DeleteNewest => "delete-newest",
            VaultError::UnderBackup => "under-backup",
            VaultError::Exists => "exists",
            VaultError::Missing => "missing",
            VaultError::Entropy => "entropy",
            VaultError::Io(_) => "io",
            VaultError::ClockBehind => "clock-behind",
            VaultError::BlobDiffers => "blob-differs",
            VaultError::BlobMismatch => "blob-mismatch",
            VaultError::Record => "record",
            VaultError::ForeignFile => "foreign-file",
            VaultError::Store(_) => "store",
            VaultError::PartlyHeld => "partly-held",
            VaultError::UnknownRecord => "unknown-record",
            VaultError::BadCode => "bad-code",
            VaultError::NoCheckpoint => "no-checkpoint",
            VaultError::AlreadyErased => "already-erased",
            VaultError::WrongKey => "wrong-key",
            VaultError::BadRole => "bad-role",
            VaultError::LowOrderKey => "low-order-key",
            VaultError::DamagedLog => "damaged-log",
        }
    }
}

impl From<pneuma_store::StoreError> for VaultError {
    /// `store`, with CER's code; CER's detail, which may name a path, is
    /// dropped.
    fn from(err: pneuma_store::StoreError) -> VaultError {
        VaultError::Store(err.code_str())
    }
}

impl From<io::Error> for VaultError {
    fn from(err: io::Error) -> VaultError {
        VaultError::Io(err.kind())
    }
}
