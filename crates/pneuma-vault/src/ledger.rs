//! The two CER logs the vault writes (contract section 7): `SqliteLog`, a
//! store on disk in `store/`, and `MemLog`, in memory, for tests. Both are
//! used unchanged; this trait only names how each is created, opened again
//! and made durable.

use std::path::{Path, PathBuf};

use evidence_store::{Clock, LogWrite, MemLog, Signer, SqliteLog, StoreError};

/// The names CER writes in `store/`: the log, its write-ahead log and
/// shared memory, and the lease.
pub const STORE_FILES: [&str; 4] = ["log.db", "log.db-wal", "log.db-shm", "LOCK"];

/// What a CER init that was killed can leave in `store/`, which the next
/// init takes over (CER `crates/evidence-store/src/sqlite/mod.rs:99-105`).
pub const INIT_LEFTOVERS: [&str; 5] = [
    "LOCK",
    "log.db.init",
    "log.db.init-journal",
    "log.db.init-wal",
    "log.db.init-shm",
];

/// A CER log the vault can hold.
pub trait Ledger: LogWrite + Sized {
    /// Create the log in `store`, which holds nothing but what a killed
    /// init leaves, at epoch 1.
    fn create(
        store: &Path,
        name: &str,
        signer: &dyn Signer,
        clock: Box<dyn Clock>,
    ) -> Result<Self, StoreError>;

    /// Open the log in `store` for writing.
    fn open(store: &Path, clock: Box<dyn Clock>) -> Result<Self, StoreError>;

    /// Close the writer and open the log in `store` again, with `clock`
    /// where the log takes a clock when it opens.
    fn reopen(self, store: &Path, clock: Box<dyn Clock>) -> Result<Self, StoreError>;

    /// The file `sync_durable` flushes after each commit: `store/log.db-wal`
    /// for a store on disk, none for a log in memory.
    fn wal(&self) -> Option<PathBuf>;
}

impl Ledger for SqliteLog {
    fn create(
        store: &Path,
        name: &str,
        signer: &dyn Signer,
        clock: Box<dyn Clock>,
    ) -> Result<SqliteLog, StoreError> {
        SqliteLog::init(store, name, signer, clock)
    }

    fn open(store: &Path, clock: Box<dyn Clock>) -> Result<SqliteLog, StoreError> {
        SqliteLog::open(store, clock)
    }

    fn reopen(self, store: &Path, clock: Box<dyn Clock>) -> Result<SqliteLog, StoreError> {
        // The writer releases the lease when it is dropped, before the
        // next one takes it.
        drop(self);
        SqliteLog::open(store, clock)
    }

    fn wal(&self) -> Option<PathBuf> {
        Some(self.dir().join("log.db-wal"))
    }
}

impl Ledger for MemLog {
    fn create(
        _store: &Path,
        name: &str,
        signer: &dyn Signer,
        clock: Box<dyn Clock>,
    ) -> Result<MemLog, StoreError> {
        MemLog::init(name, signer, clock)
    }

    /// A log in memory is gone once its writer is: `S_NOT_A_STORE`.
    fn open(store: &Path, _clock: Box<dyn Clock>) -> Result<MemLog, StoreError> {
        Err(StoreError::NotAStore(store.to_path_buf()))
    }

    /// `MemLog::reopen`: the epoch goes up by one, and the log keeps the
    /// clock it was created with, which the vault's batch clock is.
    fn reopen(mut self, _store: &Path, _clock: Box<dyn Clock>) -> Result<MemLog, StoreError> {
        MemLog::reopen(&mut self);
        Ok(self)
    }

    fn wal(&self) -> Option<PathBuf> {
        None
    }
}
