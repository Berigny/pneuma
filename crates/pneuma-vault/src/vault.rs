//! The vault's writes (contract sections 7 to 9): init and open over a CER
//! log, rule-set records, write batches with their blobs and data keys,
//! the idempotency lookup before each capture, the durable sync after each
//! commit, and the start-up sweep.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use pneuma_evidence::json;
use pneuma_log::SubjectKey;
use pneuma_profile::{
    seal, Content, Data, Kind, MemFactLog, PrevForm, Record, RecordId, Seq, Timestamp, PROFILE,
    SYSTEM,
};
use pneuma_store::{CheckpointInfo, Clock, Item, LogRead, Receipt, SeedSigner, Signer};
use zeroize::Zeroizing;

use crate::anchor_file::{check_anchor_file, write_anchor_file, AnchorFile, AnchorVerdict};
use crate::blob::{open_blob, seal_blob, BlobId, BlobPlain, IdemKey, SealedBlob};
use crate::custody::{
    open_keys, resume, rewrite_keys, write_new_keys, BatchStep, FaultPoint, RecoverySeal,
};
use crate::durable::{read_if_any, write_temp_out, Durable};
use crate::entropy::Entropy;
use crate::erasure::Derived;
use crate::error::VaultError;
use crate::gate::Gate;
use crate::hits::Hits;
use crate::idem::IdemMap;
use crate::key::Key;
use crate::keyfile::{KeyFile, RECOVERY_LEN};
use crate::ledger::{Ledger, INIT_LEFTOVERS, STORE_FILES};
use crate::reapply::{RestoreCheck, Unchecked};
use crate::store::KeyStore;
use crate::sweep::{record_of_folder, Listing, Sweep};

/// An anchor file to compare the log with at start-up, the recovery seal a
/// re-applied erasure's change writes under, and the derived stores it
/// drops the record from.
pub(crate) type Anchored<'a, 'b, 'c> = (
    &'a AnchorFile,
    &'a dyn RecoverySeal,
    &'b mut [&'c mut dyn Derived],
);

/// CER's folder in the vault folder: CER's files only.
pub const STORE: &str = "store";

/// The blobs' folder in the vault folder: `blobs/<record>/<blob id>`.
pub const BLOBS: &str = "blobs";

/// The seams a vault writes through (foundation 3.3, "Seams").
pub struct Seams {
    /// Where each generation's key-encryption key is kept.
    pub keys: Box<dyn KeyStore>,
    /// Where salts, ids, keys and nonces come from.
    pub entropy: Box<dyn Entropy>,
    /// Every sync, the log's write-ahead log after each commit included.
    pub durable: Box<dyn Durable>,
    /// Where tests stop a batch or a change, as a crash would.
    pub faults: Box<dyn FaultPoint>,
}

/// The rule-set records of the shipped sets, read at a seq whose
/// `received_at` is the time given: `pneuma_decide::Shipped::records`.
pub type RuleRecords<'a> = &'a dyn Fn(Seq, Timestamp) -> Vec<Record>;

/// One capture's write batch: its blobs, each sealed for its record, and
/// every record of the batch in batch order, the blob records among them
/// (foundation 3.3, "One batch per capture").
#[derive(Debug, Default)]
pub struct CaptureBatch {
    /// Each blob record's id and its sealed blob.
    pub blobs: Vec<(RecordId, SealedBlob)>,
    /// The records, in batch order.
    pub records: Vec<Record>,
}

/// What a write batch did (contract section 9.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Written {
    /// The batch was written: CER's receipts, one per record, in batch
    /// order.
    New(Vec<Receipt>),
    /// Every blob record of the batch is held already, by an idempotency
    /// key: the receipts of the batch that wrote the last of them, read
    /// back from the log, each with `duplicate: true`. Nothing was written;
    /// the log was synced first if they lay past the seq it was synced
    /// through.
    Already(Vec<Receipt>),
    /// Every blob record of the batch is held already, and the last of them
    /// by a key the map keeps for an erased record, as question 26's
    /// default keeps a key built from a client event id (contract section
    /// 15.5): the erased record's original receipts, read back from the
    /// log, each with `duplicate: true`, marked erased by this variant.
    /// Nothing was written, as for `Already`.
    Erased(Vec<Receipt>),
}

impl Written {
    /// The receipts, either way.
    pub fn receipts(&self) -> &[Receipt] {
        match self {
            Written::New(r) | Written::Already(r) | Written::Erased(r) => r,
        }
    }

    /// The receipts, either way, owned.
    pub fn into_receipts(self) -> Vec<Receipt> {
        match self {
            Written::New(r) | Written::Already(r) | Written::Erased(r) => r,
        }
    }
}

/// Optional elapsed times for a synthetic run. This observer has no access
/// to keys, records or paths. A stage is charged only when it finishes.
#[cfg(feature = "open-timing")]
pub(crate) struct OpenStages {
    since: std::time::Instant,
    elapsed: std::collections::BTreeMap<&'static str, u128>,
}

#[cfg(feature = "open-timing")]
impl OpenStages {
    fn start() -> Self {
        Self {
            since: std::time::Instant::now(),
            elapsed: Default::default(),
        }
    }

    pub(crate) fn mark(&mut self, stage: &'static str) {
        let now = std::time::Instant::now();
        self.elapsed
            .insert(stage, now.duration_since(self.since).as_micros());
        self.since = now;
    }
}

#[cfg(feature = "open-timing")]
impl<L: Ledger> Vault<L> {
    /// Non-overlapping wall times in microseconds for this successful open.
    /// The log and blob listing are read concurrently. Only the wait left
    /// at the join is charged to the listing. Never persisted or exported.
    pub fn open_timing_us(&self) -> std::collections::BTreeMap<&'static str, u128> {
        self.open_stages.elapsed.clone()
    }
}

/// The folder that holds a record's blob: `blobs/` and the 64 hex digits of
/// its id.
pub fn blob_folder(dir: &Path, record: &RecordId) -> PathBuf {
    let digits = record.as_str().strip_prefix("sha256:").unwrap_or("");
    dir.join(BLOBS).join(digits)
}

/// The one ingester: the vault folder, its CER log, its keys and its
/// seams, and what it reads from the log, kept in memory as each batch
/// lands: the idempotency map, the open-time check's verdicts, the fact
/// log and the records erased; and what the start-up found when it
/// compared the log with an anchor file.
pub struct Vault<L: Ledger> {
    pub(crate) dir: PathBuf,
    pub(crate) log: L,
    pub(crate) gate: Gate,
    pub(crate) keys: KeyFile,
    pub(crate) seams: Seams,
    pub(crate) last: Timestamp,
    pub(crate) map: IdemMap,
    pub(crate) hits: Hits,
    pub(crate) facts: MemFactLog,
    pub(crate) erased: BTreeSet<RecordId>,
    /// The next seq to read into memory.
    pub(crate) next: u64,
    /// The seq through which this vault has synced the log: 0 at each
    /// start-up, which cannot know what a stop left unsynced.
    pub(crate) synced: Cell<u64>,
    /// What the start-up's comparison with an anchor file found.
    pub(crate) restore: RestoreCheck,
    #[cfg(feature = "open-timing")]
    pub(crate) open_stages: OpenStages,
}

impl<L: Ledger> Vault<L> {
    /// Create a vault in `dir` (contract section 7.1): `store/` must hold
    /// nothing but what a killed CER init leaves, `blobs/` no record
    /// folder, and a key file the key store opens no data key (`exists`
    /// otherwise), since an init cut short leaves none of them. The key
    /// file comes first, sealing `store_seed`, the store key's seed
    /// (reading 80), then the log, its genesis signed by that key, then the
    /// start-up of [`Vault::open`], which writes every rule set as a
    /// record. A key file an init cut short left must seal the same seed,
    /// else `exists`.
    #[allow(clippy::too_many_arguments)]
    pub fn init(
        dir: &Path,
        mut seams: Seams,
        clock: Box<dyn Clock>,
        name: &str,
        store_seed: &Key,
        recovery: [u8; RECOVERY_LEN],
        rules: RuleRecords<'_>,
    ) -> Result<Vault<L>, VaultError> {
        fs::create_dir_all(dir)?;
        let store = dir.join(STORE);
        if only_names(&store, &INIT_LEFTOVERS)?.is_err() || holds_records(&dir.join(BLOBS))? {
            return Err(VaultError::Exists);
        }
        let keys = init_keys(dir, &mut seams, recovery, store_seed)?;
        let same = keys
            .store
            .as_ref()
            .is_some_and(|k| k.as_bytes() == store_seed.as_bytes());
        if !keys.data.is_empty() || !same {
            return Err(VaultError::Exists);
        }
        make_dirs(dir, seams.durable.as_ref())?;
        let gate = Gate::new(clock);
        gate.open_past(None)?;
        let signer = seed_signer(store_seed)?;
        let log = L::create(&store, name, &signer, gate.clock())?;
        Vault::start(dir.to_path_buf(), seams, gate, log, rules, None)
    }

    /// Open the vault in `dir` (contract section 7.2): `foreign-file` when
    /// `store/` holds a name CER does not write; then the log, and the
    /// start-up: a change of key generation a crash cut short is finished,
    /// the key file opened, the log read, orphan blobs swept when the
    /// open-time check found no damage, and any rule set whose hash the
    /// log does not hold written, in one batch.
    pub fn open(
        dir: &Path,
        seams: Seams,
        clock: Box<dyn Clock>,
        rules: RuleRecords<'_>,
    ) -> Result<Vault<L>, VaultError> {
        let store = dir.join(STORE);
        only_names(&store, &STORE_FILES)?.map_err(|()| VaultError::ForeignFile)?;
        let gate = Gate::new(clock);
        #[cfg(feature = "open-timing")]
        let started = std::time::Instant::now();
        let log = L::open(&store, gate.clock())?;
        #[cfg(feature = "open-timing")]
        let ledger_us = started.elapsed().as_micros();
        let vault = Vault::start(dir.to_path_buf(), seams, gate, log, rules, None)?;
        #[cfg(feature = "open-timing")]
        let vault = {
            let mut measured = vault;
            measured.open_stages.elapsed.insert("ledger", ledger_us);
            measured
        };
        Ok(vault)
    }

    /// Close the log's writer and open the vault again, as [`Vault::open`]
    /// does, with the same seams and clock.
    pub fn reopen(self, rules: RuleRecords<'_>) -> Result<Vault<L>, VaultError> {
        let Vault {
            dir,
            log,
            gate,
            seams,
            ..
        } = self;
        let store = dir.join(STORE);
        only_names(&store, &STORE_FILES)?.map_err(|()| VaultError::ForeignFile)?;
        let log = log.reopen(&store, gate.clock())?;
        Vault::start(dir, seams, gate, log, rules, None)
    }

    /// The start-up: a change cut short finished, the key file opened, the
    /// log compared with the anchor file when there is one and any erasure
    /// it lacks re-applied (section 17), then the log read, the sweep and
    /// the rule sets written.
    pub(crate) fn start(
        dir: PathBuf,
        mut seams: Seams,
        gate: Gate,
        log: L,
        rules: RuleRecords<'_>,
        anchor: Option<Anchored<'_, '_, '_>>,
    ) -> Result<Vault<L>, VaultError> {
        #[cfg(feature = "open-timing")]
        let mut open_stages = OpenStages::start();
        resume(&dir, seams.keys.as_mut(), seams.durable.as_ref())?;
        #[cfg(feature = "open-timing")]
        open_stages.mark("resume_generation");
        let keys = open_keys(&dir, seams.keys.as_ref())?;
        #[cfg(feature = "open-timing")]
        open_stages.mark("open_keys");
        let last = head_received(&log)?;
        let mut vault = Vault {
            dir,
            log,
            gate,
            keys,
            seams,
            last,
            map: IdemMap::default(),
            hits: Hits::default(),
            facts: MemFactLog::new(),
            erased: BTreeSet::new(),
            next: 1,
            synced: Cell::new(0),
            restore: RestoreCheck::Unchecked(Unchecked::NoAnchor),
            #[cfg(feature = "open-timing")]
            open_stages,
        };
        if let Some((file, recovery, derived)) = anchor {
            vault = vault.check_restore(file, recovery, derived)?;
        }
        #[cfg(feature = "open-timing")]
        vault.open_stages.mark("head_and_restore");
        // The sweep's listing of the blobs folder is read while the log is:
        // it reads only that folder, which nothing changes until the sweep.
        let blobs = vault.dir.join(BLOBS);
        let listing = std::thread::scope(|scope| {
            let listing = scope.spawn(|| Listing::read(&blobs));
            let loaded = vault.load();
            let listing = match listing.join() {
                Ok(listing) => listing,
                Err(panic) => std::panic::resume_unwind(panic),
            };
            loaded.map(|()| listing)
        })?;
        #[cfg(feature = "open-timing")]
        vault.open_stages.mark("listing_join");
        if !vault.hits.damaged() {
            vault.sweep(listing?)?;
        }
        #[cfg(feature = "open-timing")]
        vault.open_stages.mark("sweep");
        vault.write_rules(rules)?;
        #[cfg(feature = "open-timing")]
        vault.open_stages.mark("rules");
        Ok(vault)
    }

    /// The vault folder.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The log, for reading.
    pub fn log(&self) -> &L {
        &self.log
    }

    /// The `received_at` of the last batch, which the next must pass.
    pub fn last_received(&self) -> Timestamp {
        self.last
    }

    /// A blob's plaintext: a fresh salt drawn from the entropy, and the
    /// witness bytes hashed under the key file's witness key.
    pub fn plain(
        &mut self,
        witness: &[u8],
        idem: Vec<IdemKey>,
        redacted: &[u8],
    ) -> Result<BlobPlain, VaultError> {
        BlobPlain::new(
            self.seams.entropy.as_mut(),
            &self.keys.witness,
            witness,
            idem,
            redacted,
        )
    }

    /// Seal a record's plaintext as its blob, once: a retry of the batch
    /// passes the same sealed blob, so its bytes are identical.
    pub fn seal_blob(
        &mut self,
        plain: &BlobPlain,
        record: &RecordId,
    ) -> Result<SealedBlob, VaultError> {
        seal_blob(self.seams.entropy.as_mut(), plain, record)
    }

    /// Write a capture as one batch (contract sections 8.1 and 9.2): its
    /// blobs' idempotency keys looked up first, and when every blob record
    /// is held, the original receipts with nothing written; otherwise its
    /// blobs, its data keys, then one `commit` of its records, then
    /// `sync_durable` on the log's write-ahead log, and only then its
    /// receipts, one per record in batch order. `partly-held` when some
    /// blob records are held and others not.
    pub fn write_capture(&mut self, batch: &CaptureBatch) -> Result<Written, VaultError> {
        self.write(&batch.blobs, &batch.records)
    }

    /// Append events as one batch (contract section 8.2): a kind that
    /// replaces its `prev` is appended only if its subject and lane's heads
    /// are exactly its `prev`, so a race gives `store: S_STALE_HEADS`; an
    /// event already held gives its receipt with `duplicate: true`, which
    /// is success. A blob record is refused: it comes with its blob.
    pub fn append_events(&mut self, events: &[Record]) -> Result<Vec<Receipt>, VaultError> {
        self.write(&[], events).map(Written::into_receipts)
    }

    /// One write batch.
    fn write(
        &mut self,
        blobs: &[(RecordId, SealedBlob)],
        records: &[Record],
    ) -> Result<Written, VaultError> {
        let sealed = records
            .iter()
            .map(Sealed::of)
            .collect::<Result<Vec<Sealed>, VaultError>>()?;
        let plains = check_blobs(blobs, records, &sealed)?;
        if sealed.is_empty() {
            return Ok(Written::New(Vec::new()));
        }
        if let Some(written) = self.held(&plains)? {
            return Ok(written);
        }
        self.gate.open_past(Some(self.last))?;
        self.commit_opened(blobs, &sealed, &plains)
    }

    /// The rest of a write batch, once its clock has opened it past the
    /// last batch's `received_at`: its blobs and their folders, its data
    /// keys, made durable together, then one `commit`, the new lines read,
    /// then the log synced, with a fault point after each step.
    pub(crate) fn commit_opened(
        &mut self,
        blobs: &[(RecordId, SealedBlob)],
        sealed: &[Sealed],
        plains: &[(RecordId, BlobPlain)],
    ) -> Result<Written, VaultError> {
        self.commit_with_tail(blobs, sealed, plains, &[])
    }

    /// Publish fresh sealed carriers and their signed application descriptors
    /// under the same writer lease, durability barrier and log transaction.
    /// The tail is for non-profile objects and their attestations only.
    /// The application checks the signed bindings on read. No idempotency
    /// shortcut may acknowledge a descriptor that was never committed.
    pub fn publish(
        &mut self,
        batch: &CaptureBatch,
        tail: &[Item<'_>],
    ) -> Result<Written, VaultError> {
        let sealed = batch
            .records
            .iter()
            .map(Sealed::of)
            .collect::<Result<Vec<_>, _>>()?;
        let plains = check_blobs(&batch.blobs, &batch.records, &sealed)?;
        if tail.is_empty() || plains.iter().any(|(_, plain)| !plain.idem.is_empty()) {
            return Err(VaultError::Record);
        }
        for pair in tail.chunks(2) {
            let [Item::Object {
                bytes,
                if_heads: Some(_),
            }, Item::Attestation { .. }] = pair
            else {
                return Err(VaultError::Record);
            };
            let checked = pneuma_evidence::object::check(bytes).map_err(|_| VaultError::Record)?;
            if pneuma_profile::check_profile(&checked.value).is_ok() {
                return Err(VaultError::Record);
            }
        }
        self.gate.open_past(Some(self.last))?;
        self.commit_with_tail(&batch.blobs, &sealed, &plains, tail)
    }

    fn commit_with_tail(
        &mut self,
        blobs: &[(RecordId, SealedBlob)],
        sealed: &[Sealed],
        plains: &[(RecordId, BlobPlain)],
        tail: &[Item<'_>],
    ) -> Result<Written, VaultError> {
        if !blobs.is_empty() {
            self.write_blobs(blobs)?;
            self.seams.faults.batch(BatchStep::KeysWritten)?;
        }
        let items: Vec<Item<'_>> = sealed
            .iter()
            .map(|s| Item::Object {
                bytes: &s.bytes,
                if_heads: s.heads.as_deref(),
            })
            .chain(tail.iter().copied())
            .collect();
        let receipts = self.log.commit(&items)?;
        if let Some(new) = receipts.iter().find(|r| !r.duplicate) {
            self.last = parse_time(&new.received_at)?;
        }
        for (record, plain) in plains {
            self.map.add(record, plain);
        }
        self.follow()?;
        self.seams.faults.batch(BatchStep::Committed)?;
        self.sync_log()?;
        self.seams.faults.batch(BatchStep::Synced)?;
        Ok(Written::New(receipts))
    }

    /// The store key's signer, from the seed the key file seals (reading
    /// 80), so a vault restored from the recovery secret alone can sign
    /// its checkpoints. `None` for a key file of format `pneuma-keys/0`,
    /// which seals none.
    pub fn store_signer(&self) -> Result<Option<SeedSigner>, VaultError> {
        self.keys.store.as_ref().map(seed_signer).transpose()
    }

    /// Write a checkpoint over every entry so far (contract section 14.1;
    /// foundation 3.3, "Checkpoint"): CER's `checkpoint` through the store
    /// key's signer, as a batch of its own, opened past the last batch's
    /// `received_at`, then the new lines read and the log synced before
    /// the checkpoint is returned. A signer that is not the store key's is
    /// refused (`store: S_STORE_KEY`) before the clock is read, so nothing
    /// is written. The fault points of a batch's last two steps,
    /// `Committed` and `Synced`, stop it as they stop an event batch.
    pub fn checkpoint(&mut self, signer: &dyn Signer) -> Result<CheckpointInfo, VaultError> {
        if signer.public_key() != self.log.genesis().key {
            return Err(VaultError::Store("S_STORE_KEY"));
        }
        self.gate.open_past(Some(self.last))?;
        let info = self.log.checkpoint(signer)?;
        self.last = head_received(&self.log)?;
        self.follow()?;
        self.seams.faults.batch(BatchStep::Committed)?;
        self.sync_log()?;
        self.seams.faults.batch(BatchStep::Synced)?;
        Ok(info)
    }

    /// The anchor file of the log's newest checkpoint (contract section
    /// 14.2): `no-checkpoint` when the log has none.
    pub fn anchor_file(&self) -> Result<AnchorFile, VaultError> {
        AnchorFile::of(&self.log)
    }

    /// Write the anchor file of the log's newest checkpoint to `path`,
    /// which the person keeps off the machine, through the durable seam
    /// and the fault points of [`AnchorStep`](crate::AnchorStep) (contract
    /// section 14.4); a retry succeeds only on identical bytes. Returns the
    /// file written.
    pub fn write_anchor_file(&mut self, path: &Path) -> Result<AnchorFile, VaultError> {
        let anchor = self.anchor_file()?;
        write_anchor_file(
            path,
            &anchor,
            self.seams.durable.as_ref(),
            self.seams.faults.as_mut(),
        )?;
        Ok(anchor)
    }

    /// Check an anchor file against this vault's log ([`check_anchor_file`]).
    pub fn check_anchor_file(&self, anchor: &AnchorFile) -> AnchorVerdict {
        check_anchor_file(&self.log, anchor)
    }

    /// The receipts of the batch that wrote the batch's blob records, when
    /// each has an idempotency key the map holds: those of the record the
    /// last one's key names, `Erased` when a tombstone names that record
    /// and `Already` otherwise. None when none is held; `partly-held` when
    /// some are and some are not.
    fn held(&self, plains: &[(RecordId, BlobPlain)]) -> Result<Option<Written>, VaultError> {
        let found: Vec<&RecordId> = plains
            .iter()
            .filter_map(|(_, plain)| plain.idem.iter().find_map(|key| self.map.get(key)))
            .collect();
        match found.last() {
            None => Ok(None),
            Some(record) if found.len() == plains.len() => {
                let receipts = self.synced_batch_of(record)?;
                Ok(Some(if self.erased.contains(*record) {
                    Written::Erased(receipts)
                } else {
                    Written::Already(receipts)
                }))
            }
            Some(_) => Err(VaultError::PartlyHeld),
        }
    }

    /// `sync_durable` on the log's write-ahead log, then the log is synced
    /// through its head (foundation 3.3, "Durable on macOS").
    pub(crate) fn sync_log(&self) -> Result<(), VaultError> {
        let head = self.log.head()?.seq;
        if let Some(wal) = self.log.wal() {
            let f = crate::open_for_sync(&wal)?;
            self.seams.durable.sync(&f, &wal)?;
        }
        self.synced.set(head);
        Ok(())
    }

    /// The receipts of the batch that wrote this record, read back from
    /// the log, with the log synced once first when any lies past the seq
    /// it is synced through: no receipt is returned before its entry is
    /// durable, whether it was written now or before a stop (contract
    /// section 9.2, reading 23).
    pub(crate) fn synced_batch_of(&self, record: &RecordId) -> Result<Vec<Receipt>, VaultError> {
        let receipts = self.batch_of(record)?;
        if receipts.iter().any(|r| r.seq > self.synced.get()) {
            self.sync_log()?;
        }
        Ok(receipts)
    }

    /// A capture's blobs and data keys, durable before its `commit`
    /// (contract section 8.4): each new blob file handed to the drive and
    /// renamed into its record's folder, a fault point after each; then
    /// each blob record's folder and `blobs/` handed to the drive once for
    /// the batch, whether its blob is new or an earlier try's; then the key
    /// file, when a data key is new, written with a full flush of its
    /// temporary file and of the vault folder, which makes everything
    /// handed to the drive before it durable. When no data key is new,
    /// `blobs/` gets that full flush instead. `blob-differs` when a blob id
    /// already holds another key, before any folder is handed on.
    fn write_blobs(&mut self, blobs: &[(RecordId, SealedBlob)]) -> Result<(), VaultError> {
        let mut folders = Vec::with_capacity(blobs.len() + 1);
        for (record, blob) in blobs {
            folders.push(write_blob(
                &self.dir,
                record,
                blob,
                self.seams.durable.as_ref(),
            )?);
            self.seams.faults.batch(BatchStep::BlobWritten)?;
        }
        folders.push(self.dir.join(BLOBS));
        let keys = self.with_data_keys(blobs)?;
        write_out_folders(&folders, self.seams.durable.as_ref(), keys.is_none())?;
        if let Some(keys) = keys {
            self.rewrite(keys)?;
        }
        Ok(())
    }

    /// The key file with each blob's data key, when one is new; `None` when
    /// it holds them all, and `blob-differs` when a blob id already holds
    /// another key.
    fn with_data_keys(
        &self,
        blobs: &[(RecordId, SealedBlob)],
    ) -> Result<Option<KeyFile>, VaultError> {
        let mut next = self.keys.clone();
        let mut added = false;
        for (_, blob) in blobs {
            match next.data.get(&blob.id) {
                Some(key) if key.as_bytes() == blob.key.as_bytes() => {}
                Some(_) => return Err(VaultError::BlobDiffers),
                None => {
                    next.data.insert(blob.id, blob.key.clone());
                    added = true;
                }
            }
        }
        Ok(added.then_some(next))
    }

    /// Write the key file with these keys, then hold them.
    pub(crate) fn rewrite(&mut self, keys: KeyFile) -> Result<(), VaultError> {
        rewrite_keys(
            &self.dir,
            &keys,
            self.seams.keys.as_ref(),
            self.seams.entropy.as_mut(),
            self.seams.durable.as_ref(),
        )?;
        self.keys = keys;
        Ok(())
    }

    /// The start-up sweep, after the log is read and only when the
    /// open-time check found no damage. Make the key file durable before
    /// removing any orphan folder that identified keys to drop.
    fn sweep(&mut self, listing: Listing) -> Result<(), VaultError> {
        let blobs = self.dir.join(BLOBS);
        let sweep = Sweep::scan(listing, &|record| self.hits.holds(record));
        if sweep.has_orphans() {
            let mut next = self.keys.clone();
            next.data.retain(|id, _| !sweep.orphan_keys.contains(id));
            if next.data.len() != self.keys.data.len() {
                self.rewrite(next)?;
            } else {
                // A previous sweep may have renamed the rewritten key file
                // and stopped before its directory sync.
                self.seams
                    .durable
                    .sync(&crate::open_for_sync(&self.dir)?, &self.dir)?;
            }
        }
        sweep.remove(&blobs, self.seams.durable.as_ref())
    }

    /// Write, in one batch, the record of every rule set whose hash the
    /// log does not hold, read at the head.
    fn write_rules(&mut self, rules: RuleRecords<'_>) -> Result<(), VaultError> {
        let head = self.log.head()?;
        let mut missing = Vec::new();
        for record in rules(Seq(head.seq), self.last) {
            if !self.holds_rule_set(&record)? {
                missing.push(record);
            }
        }
        self.write(&[], &missing).map(|_| ())
    }

    /// Whether the log holds a rule-set record of this record's set and
    /// hash: one of the heads of its subject in the rule-set lane, whose
    /// profile data names the same hash. `record` when it is not a rule-set
    /// record with a hash.
    fn holds_rule_set(&self, record: &Record) -> Result<bool, VaultError> {
        let hash = match (record.kind, record.data.get("hash").and_then(Data::as_text)) {
            (Kind::Rules, Some(hash)) => hash,
            _ => return Err(VaultError::Record),
        };
        let subject = SubjectKey {
            system: SYSTEM.to_string(),
            r#type: record.subject.kind.name().to_string(),
            key: record.subject.key.clone(),
        };
        for id in self.log.heads(&subject, Kind::Rules.lane())? {
            let held = self.log.object(&id)?.ok_or(VaultError::Store("S_IO"))?;
            let value =
                json::parse(held.bytes.as_bytes()).map_err(|_| VaultError::Store("S_IO"))?;
            let found = value
                .get("ext")
                .and_then(|ext| ext.get(PROFILE))
                .and_then(|data| data.get("hash"))
                .and_then(json::Value::as_str);
            if found == Some(hash) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// A record of a batch, sealed: its id, its canonical bytes, and for a kind
/// that replaces its `prev`, the heads its subject and lane must have.
pub(crate) struct Sealed {
    pub(crate) id: RecordId,
    pub(crate) bytes: Vec<u8>,
    heads: Option<Vec<String>>,
}

impl Sealed {
    /// `record` when the profile refuses it.
    pub(crate) fn of(record: &Record) -> Result<Sealed, VaultError> {
        let (id, bytes) = seal(record).map_err(|_| VaultError::Record)?;
        let heads = (record.kind.prev() == PrevForm::Replaces)
            .then(|| record.prev.iter().map(|p| p.as_str().to_string()).collect());
        Ok(Sealed { id, bytes, heads })
    }
}

/// `Ok(Ok(()))` when `dir` is absent or holds only these names, `Ok(Err(()))`
/// when it holds another.
pub(crate) fn only_names(dir: &Path, names: &[&str]) -> Result<Result<(), ()>, VaultError> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Ok(())),
        Err(err) => return Err(err.into()),
    };
    for entry in entries {
        let name = entry?.file_name();
        if !names.iter().any(|n| name.to_str() == Some(n)) {
            return Ok(Err(()));
        }
    }
    Ok(Ok(()))
}

/// Whether `blobs` holds a record folder: a blob is written only after the
/// log exists, so an init cut short leaves none.
fn holds_records(blobs: &Path) -> Result<bool, VaultError> {
    let entries = match fs::read_dir(blobs) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(err) => return Err(err.into()),
    };
    for entry in entries {
        let entry = entry?;
        if entry
            .file_name()
            .to_str()
            .and_then(record_of_folder)
            .is_some()
            && entry.file_type()?.is_dir()
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The key file for a new vault: the one an init cut short left, if the
/// key store opens it; a new one when the store holds no key, written over
/// any key file there, which seals nothing since the vault has no log
/// (contract section 7.1).
fn init_keys(
    dir: &Path,
    seams: &mut Seams,
    recovery: [u8; RECOVERY_LEN],
    store: &Key,
) -> Result<KeyFile, VaultError> {
    match open_keys(dir, seams.keys.as_ref()) {
        Err(VaultError::NoGeneration) => write_new_keys(
            dir,
            seams.keys.as_mut(),
            seams.entropy.as_mut(),
            seams.durable.as_ref(),
            recovery,
            store.clone(),
        ),
        found => found,
    }
}

/// `store/` and `blobs/`, each created if absent, then the vault folder
/// synced once if either was.
fn make_dirs(dir: &Path, d: &dyn Durable) -> Result<(), VaultError> {
    let mut made = false;
    for name in [STORE, BLOBS] {
        match fs::create_dir(dir.join(name)) {
            Ok(()) => made = true,
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(err.into()),
        }
    }
    if made {
        d.sync(&crate::open_for_sync(dir)?, dir)?;
    }
    Ok(())
}

/// The `received_at` of the log's last entry.
pub(crate) fn head_received(log: &dyn LogRead) -> Result<Timestamp, VaultError> {
    let head = log.head()?;
    let lines = log.lines(head.seq, 1)?;
    let (_, line) = lines.first().ok_or(VaultError::Store("S_IO"))?;
    let value = json::parse(line.as_bytes()).map_err(|_| VaultError::Store("S_IO"))?;
    let text = value
        .get("entry")
        .and_then(|e| e.get("received_at"))
        .and_then(json::Value::as_str)
        .ok_or(VaultError::Store("S_IO"))?;
    parse_time(text)
}

fn parse_time(text: &str) -> Result<Timestamp, VaultError> {
    pneuma_evidence::time::parse(text).map_err(|_| VaultError::Store("S_IO"))
}

/// Every blob record of the batch has exactly one blob, which opens as its
/// record's and whose plaintext is its content; every blob belongs to one
/// of them. `blob-mismatch` otherwise. Returns each blob record's id and
/// plaintext, in batch order.
fn check_blobs(
    blobs: &[(RecordId, SealedBlob)],
    records: &[Record],
    sealed: &[Sealed],
) -> Result<Vec<(RecordId, BlobPlain)>, VaultError> {
    let mut plains = Vec::new();
    for (record, Sealed { id, .. }) in records.iter().zip(sealed) {
        let Content::Blob { hash } = &record.content else {
            continue;
        };
        let mut mine = blobs.iter().filter(|(r, _)| r == id);
        let (Some((_, blob)), None) = (mine.next(), mine.next()) else {
            return Err(VaultError::BlobMismatch);
        };
        let plain =
            open_blob(&blob.file, &blob.id, id, &blob.key).map_err(|_| VaultError::BlobMismatch)?;
        if plain.content_hash()? != *hash {
            return Err(VaultError::BlobMismatch);
        }
        plains.push((id.clone(), plain));
    }
    if plains.len() != blobs.len() {
        return Err(VaultError::BlobMismatch);
    }
    Ok(plains)
}

/// Write a blob in its record's folder, the folder first if need be: to a
/// temporary name, handed to the drive, then renamed. Returns the folder,
/// which the batch hands to the drive later with the others. A retry that
/// finds the blob already written succeeds only if its bytes are
/// identical, writing nothing; another blob in the folder, or other bytes,
/// give `blob-differs`.
fn write_blob(
    dir: &Path,
    record: &RecordId,
    blob: &SealedBlob,
    d: &dyn Durable,
) -> Result<PathBuf, VaultError> {
    let folder = blob_folder(dir, record);
    let name = blob.id.to_hex();
    if let Some(found) = read_if_any(&folder.join(&name))? {
        return if found == blob.file {
            Ok(folder)
        } else {
            Err(VaultError::BlobDiffers)
        };
    }
    match fs::read_dir(&folder) {
        Ok(entries) => {
            for entry in entries {
                if entry?
                    .file_name()
                    .to_str()
                    .and_then(BlobId::parse)
                    .is_some()
                {
                    return Err(VaultError::BlobDiffers);
                }
            }
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => fs::create_dir(&folder)?,
        Err(err) => return Err(err.into()),
    }
    let tmp = write_temp_out(&folder, &name, &blob.file, d)?;
    fs::rename(&tmp, folder.join(&name))?;
    Ok(folder)
}

/// Hand each folder to the drive, in order, the last with a full flush
/// when `flush_last` is set (contract section 8.4).
fn write_out_folders(
    folders: &[PathBuf],
    d: &dyn Durable,
    flush_last: bool,
) -> Result<(), VaultError> {
    let Some((last, rest)) = folders.split_last() else {
        return Ok(());
    };
    for folder in rest {
        d.write_out(&crate::open_for_sync(folder)?, folder)?;
    }
    let f = crate::open_for_sync(last)?;
    if flush_last {
        d.sync(&f, last)?;
    } else {
        d.write_out(&f, last)?;
    }
    Ok(())
}

/// CER's signer for a store key's seed.
fn seed_signer(seed: &Key) -> Result<SeedSigner, VaultError> {
    let hex = Zeroizing::new(crate::hex::encode(seed.as_bytes()));
    SeedSigner::from_hex(&hex).map_err(|_| VaultError::Store("S_STORE_KEY"))
}
