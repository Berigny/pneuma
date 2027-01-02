//! Erasure (contract section 15, step F5.1b): the one module that removes a
//! record's content, in foundation 3.3's seven steps, each followed by a
//! fault point: the record's data key deleted; the key file changed to the
//! next generation, with a new snapshot key, under a new key-encryption key;
//! the blob, the record's idempotency rows and its entries in each derived
//! store removed; the map and each derived store sealed again under the new
//! snapshot key; the log's writer dropped and opened again, so SQLite folds
//! its write-ahead log; and the tombstone `pneuma/erasure@1` appended, which
//! lists what remains and what was removed. Before the first step the vault
//! lists the record's matching copies, which the result returns and the
//! tombstone names. With the start-up sweep, the only place the vault
//! removes files ([scan.md](../../../docs/contracts/scan.md), section 12).

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use pneuma_log::clock::format_millis;
use pneuma_profile::{
    seal, Actor, Content, Data, FactLog, Kind, Record, RecordId, Subject, SubjectType, Timestamp,
};
use pneuma_store::Receipt;

use crate::blob::{BlobId, IdemKey};
use crate::custody::{rotate, FaultPoint, RecoverySeal, Step, KEYS};
use crate::durable::write_file;
use crate::error::VaultError;
use crate::idem::{seal_snapshot, IDEM_FILE};
use crate::ledger::{Ledger, STORE_FILES};
use crate::reads::EXACT_INDEX_FILE;
use crate::sweep::record_of_folder;
use crate::vault::{blob_folder, only_names, Sealed, Vault, BLOBS, STORE};

/// The steps of an erasure, in order (foundation 3.3, "Erasure", 1 to 7).
/// A fault point stops after any of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ErasureStep {
    /// 1. The record's data key is dropped from the key file, which is
    ///    written again at its generation.
    DataKeyDeleted,
    /// 2. The next generation's key file, with a new snapshot key, is
    ///    written under a new key-encryption key, and the recovery copy of
    ///    that key: a change's first two steps (section 13).
    NextWritten,
    /// 3. The new key is put, the previous one deleted, and both files
    ///    renamed into place: the change's last four steps.
    KeyChanged,
    /// 4. The blob, the record's idempotency rows but a kept key, and its
    ///    entries in each derived store are removed.
    Removed,
    /// 5. The map and each derived store are sealed again under the new
    ///    snapshot key.
    Resealed,
    /// 6. The log's writer is dropped and opened again, so SQLite folds
    ///    its write-ahead log into the log.
    LogReopened,
    /// 7. The tombstone is appended.
    Tombstoned,
}

impl ErasureStep {
    /// The steps, in order.
    pub const ALL: [ErasureStep; 7] = [
        ErasureStep::DataKeyDeleted,
        ErasureStep::NextWritten,
        ErasureStep::KeyChanged,
        ErasureStep::Removed,
        ErasureStep::Resealed,
        ErasureStep::LogReopened,
        ErasureStep::Tombstoned,
    ];
}

/// What a tombstone lists as remaining (the schema's `remains`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Remains {
    /// Attestations of the record's object.
    Attestations,
    /// Checkpoints whose roots cover its entry.
    Checkpoints,
    /// Matching copies that stay.
    Copies,
    /// Its entry: seq, `received_at` and epoch.
    Entry,
    /// Records and events that name it, which hold ids and codes only.
    Events,
    /// Exports and backups made before the erasure.
    Exports,
    /// A key built from a client event id, kept as an erased row.
    IdemKey,
    /// Its object: salted hash, codes, ids and counts.
    Object,
}

impl Remains {
    /// Every class, in the schema's order.
    pub const ALL: [Remains; 8] = [
        Remains::Attestations,
        Remains::Checkpoints,
        Remains::Copies,
        Remains::Entry,
        Remains::Events,
        Remains::Exports,
        Remains::IdemKey,
        Remains::Object,
    ];

    /// The class's name in the tombstone.
    pub fn name(self) -> &'static str {
        match self {
            Remains::Attestations => "attestations",
            Remains::Checkpoints => "checkpoints",
            Remains::Copies => "copies",
            Remains::Entry => "entry",
            Remains::Events => "events",
            Remains::Exports => "exports",
            Remains::IdemKey => "idem-key",
            Remains::Object => "object",
        }
    }
}

/// What a tombstone lists as removed (the schema's `removed`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Removed {
    /// The blob.
    Blob,
    /// The data key.
    DataKey,
    /// The idempotency rows.
    IdemRows,
    /// The index rows.
    IndexRows,
    /// The similarity entries.
    Similarity,
}

impl Removed {
    /// Every class, in the schema's order.
    pub const ALL: [Removed; 5] = [
        Removed::Blob,
        Removed::DataKey,
        Removed::IdemRows,
        Removed::IndexRows,
        Removed::Similarity,
    ];

    /// The class's name in the tombstone.
    pub fn name(self) -> &'static str {
        match self {
            Removed::Blob => "blob",
            Removed::DataKey => "data-key",
            Removed::IdemRows => "idem-rows",
            Removed::IndexRows => "index-rows",
            Removed::Similarity => "similarity",
        }
    }
}

/// What an erasure found that names its record, before its first step.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// An attestation of the record's object is in the log.
    pub attestations: bool,
    /// A checkpoint covers the record's entry.
    pub checkpoints: bool,
    /// Another record or event names the record.
    pub events: bool,
    /// The matching copies, each of which stays.
    pub copies: BTreeSet<RecordId>,
    /// The key the map keeps as an erased row (question 26).
    pub kept: Option<IdemKey>,
}

/// The tombstone `pneuma/erasure@1` of an erasure (contract section 15.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tombstone {
    /// The erased record, the tombstone's subject.
    pub record: RecordId,
    /// The person who asked: `human:` and 32 lowercase hex.
    pub by: String,
    /// The tombstone's `at`, the time of its batch.
    pub at: String,
    /// The key file's generation once the erasure has changed it.
    pub generation: u64,
    /// What remains.
    pub remains: BTreeSet<Remains>,
    /// What was removed.
    pub removed: BTreeSet<Removed>,
    /// The matching copies that stay.
    pub copies: BTreeSet<RecordId>,
    /// The key the map keeps as an erased row, if any.
    pub kept: Option<IdemKey>,
}

/// The classes every tombstone lists as remaining: the record's object and
/// entry stay in the log, and exports and backups made before it lie
/// outside the vault, which keeps no list of them (reading 51).
const ALWAYS: [Remains; 3] = [Remains::Entry, Remains::Exports, Remains::Object];

impl Tombstone {
    /// The tombstone of an erasure of `record` by `by` at `at`, leaving the
    /// key file at `generation`, from what it found: `remains` lists the
    /// record's entry, its object and exports always, then each class
    /// found, the copies when there is one and the kept key when there is
    /// one; `removed` lists all five classes.
    pub fn new(record: RecordId, by: &str, at: &str, generation: u64, found: Found) -> Tombstone {
        let mut remains: BTreeSet<Remains> = ALWAYS.into_iter().collect();
        for (holds, class) in [
            (found.attestations, Remains::Attestations),
            (found.checkpoints, Remains::Checkpoints),
            (found.events, Remains::Events),
            (!found.copies.is_empty(), Remains::Copies),
            (found.kept.is_some(), Remains::IdemKey),
        ] {
            if holds {
                remains.insert(class);
            }
        }
        Tombstone {
            record,
            by: by.to_string(),
            at: at.to_string(),
            generation,
            remains,
            removed: Removed::ALL.into_iter().collect(),
            copies: found.copies,
            kept: found.kept,
        }
    }

    /// The tombstone as a record of kind `erasure`.
    pub fn to_record(&self) -> Record {
        let names = |items: Vec<&str>| Data::set(items.into_iter().map(Data::text));
        Record {
            kind: Kind::Erasure,
            subject: Subject {
                kind: SubjectType::Record,
                key: self.record.as_str().to_string(),
            },
            actor: Actor::Human {
                id: self.by.clone(),
            },
            at: self.at.clone(),
            prev: Vec::new(),
            content: Content::Inline(Data::map([
                ("generation", Data::decimal(self.generation)),
                (
                    "remains",
                    names(self.remains.iter().map(|r| r.name()).collect()),
                ),
                (
                    "removed",
                    names(self.removed.iter().map(|r| r.name()).collect()),
                ),
                (
                    "copies",
                    Data::set(self.copies.iter().map(|c| Data::text(c.as_str()))),
                ),
                (
                    "kept",
                    Data::List(self.kept.iter().map(|k| Data::text(k.to_hex())).collect()),
                ),
            ])),
            data: Data::map(Vec::<(String, Data)>::new()),
        }
    }

    /// The tombstone's id and canonical bytes; `record` when the profile
    /// refuses it, as for an actor that is not a person's id or more
    /// copies than a set holds.
    pub fn seal(&self) -> Result<(RecordId, Vec<u8>), VaultError> {
        seal(&self.to_record()).map_err(|_| VaultError::Record)
    }
}

/// The key a tombstone keeps, read from its record: the first item of its
/// `kept`, when it is a key.
pub(crate) fn kept_of(record: &Record) -> Option<IdemKey> {
    let Content::Inline(inline) = &record.content else {
        return None;
    };
    inline
        .get("kept")
        .and_then(Data::as_list)
        .and_then(|kept| kept.first())
        .and_then(Data::as_text)
        .and_then(IdemKey::parse)
}

/// Who asks for an erasure, and which of the record's idempotency keys was
/// built from the client's own event id, which the map keeps as an erased
/// row (question 26; reading 46). The vault cannot tell such a key from
/// one built from the witness hash, so its caller names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErasureReason {
    /// The person: `human:` and 32 lowercase hex, the tombstone's actor.
    pub by: String,
    /// The record's key built from a client event id, if it has one.
    pub kept: Option<IdemKey>,
}

/// A store derived from the log beside the map, such as the exact index or
/// a similarity index (foundation 3.3, `Derived`): an erasure drops the
/// record from it at step 4, then seals its snapshot under the new snapshot
/// key at step 5, as `pneuma-snapshot/0` with its role, in the vault folder
/// under its role's name (reading 50).
pub trait Derived {
    /// Its role: the name of its snapshot file in the vault folder and the
    /// role its header names. One to 32 of `a`-`z`, `0`-`9` and `-`, and
    /// none of the vault's own names (`idem`, `keys`, `store`, `blobs`,
    /// `similarity`).
    fn role(&self) -> &str;

    /// Drop every entry of a record.
    fn drop_record(&mut self, id: &RecordId);

    /// Its snapshot body and the last seq it has read, which the vault
    /// seals under the snapshot key.
    fn snapshot(&self) -> (u64, Vec<u8>);
}

/// The names a derived store's role may not take: the vault's own files and
/// folders that a name without a dot could give.
const RESERVED: [&str; 6] = [
    IDEM_FILE,
    KEYS,
    STORE,
    BLOBS,
    "similarity",
    EXACT_INDEX_FILE,
];

/// What an erasure did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Erasure {
    /// The tombstone, whose `copies` are the matching copies the caller may
    /// erase too.
    pub tombstone: Tombstone,
    /// CER's receipt of the tombstone.
    pub receipt: Option<Receipt>,
}

/// An erasure's end: its result, and the vault, which the erasure takes and
/// gives back, since step 6 drops its writer. The vault is `None` only when
/// the writer, once dropped, could not be opened again; then its caller
/// opens the vault from its folder (reading 49).
#[must_use]
pub struct Erased<L: Ledger> {
    /// The vault, whose writer step 6 opened again.
    pub vault: Option<Vault<L>>,
    /// What the erasure did, or why it stopped.
    pub result: Result<Erasure, VaultError>,
}

/// Step 6 stopped: the vault, unless its writer could not be opened again,
/// and why.
pub(crate) type Lost<L> = (Option<Vault<L>>, VaultError);

/// What an erasure reads before its first step.
pub(crate) struct Plan {
    pub(crate) record: RecordId,
    pub(crate) by: String,
    pub(crate) found: Found,
}

/// A change's fault point during an erasure: the change's own, then the
/// erasure's after step 2, the change's `RecoveryWritten`. When step 3 is
/// left out, the change stops there, before its key is put.
struct During<'a> {
    faults: &'a mut dyn FaultPoint,
    without_change: bool,
    stopped: bool,
}

impl FaultPoint for During<'_> {
    fn at(&mut self, step: Step) -> Result<(), VaultError> {
        self.faults.at(step)?;
        if step == Step::RecoveryWritten {
            self.faults.erasure(ErasureStep::NextWritten)?;
            if self.without_change {
                self.stopped = true;
                return Err(VaultError::Io(io::ErrorKind::Interrupted));
            }
        }
        Ok(())
    }
}

impl<L: Ledger> Vault<L> {
    /// Erase a blob record (contract section 15): its content and every
    /// key that opens it, in foundation 3.3's seven steps, each followed by
    /// the fault point's `erasure`; see [`ErasureStep`]. The vault is
    /// taken and given back in [`Erased`], since step 6 drops its writer.
    ///
    /// Before the first step: `unknown-record` when the fact log holds no
    /// blob record of that id; `already-erased` when a tombstone names it;
    /// `bad-role` for a derived store's role; `wrong-key` when the key to
    /// keep is not the record's; `record` when the profile would refuse the
    /// tombstone. Nothing is changed then.
    ///
    /// A stop or error at a later step leaves a vault that opens and
    /// verifies; the caller opens it again and erases the record again,
    /// which finishes the erasure (section 15.6).
    pub fn erase(
        self,
        record: &RecordId,
        why: &ErasureReason,
        recovery: &dyn RecoverySeal,
        derived: &mut [&mut dyn Derived],
    ) -> Erased<L> {
        self.erase_without(record, why, recovery, derived, None)
    }

    /// [`Vault::erase`] with one step left out: the removal seam of
    /// foundation 2.5, for the test that leaving out any step fails it.
    /// With `None`, the erasure itself.
    pub fn erase_without(
        mut self,
        record: &RecordId,
        why: &ErasureReason,
        recovery: &dyn RecoverySeal,
        derived: &mut [&mut dyn Derived],
        without: Option<ErasureStep>,
    ) -> Erased<L> {
        let on = |step| without != Some(step);
        let plan = match self.plan(record, why, derived) {
            Ok(plan) => plan,
            Err(e) => return self.stopped(e),
        };
        if let Err(e) = self.remove(&plan, recovery, derived, &on) {
            return self.stopped(e);
        }
        if on(ErasureStep::LogReopened) {
            self = match self.reopen_writer() {
                Ok(v) => v,
                Err(stopped) => {
                    let (vault, e) = *stopped;
                    return Erased {
                        vault,
                        result: Err(e),
                    };
                }
            };
            if let Err(e) = self.seams.faults.erasure(ErasureStep::LogReopened) {
                return self.stopped(e);
            }
        }
        match self.tombstone(plan, on(ErasureStep::Tombstoned)) {
            Ok(erasure) => Erased {
                vault: Some(self),
                result: Ok(erasure),
            },
            Err(e) => self.stopped(e),
        }
    }

    fn stopped(self, e: VaultError) -> Erased<L> {
        Erased {
            vault: Some(self),
            result: Err(e),
        }
    }

    /// Whether a tombstone in the log names this record.
    pub fn is_erased(&self, record: &RecordId) -> bool {
        self.erased.contains(record)
    }

    /// A record's matching copies (foundation 3.3, "Matching copies";
    /// contract section 15.2): its siblings, the turns of its own client,
    /// session, turn and prompt, and the versions a fold names with it;
    /// the records a witness event joins to it, either way; and the
    /// records whose keyed witness hash in the map is its own, never read
    /// from plaintext. A record erased already is not a copy.
    /// `unknown-record` when the fact log does not hold it.
    pub fn matching_copies(&self, record: &RecordId) -> Result<BTreeSet<RecordId>, VaultError> {
        let item = self.facts.by_id(record).ok_or(VaultError::UnknownRecord)?;
        let mut out: BTreeSet<RecordId> = self.map.same_witness(record).into_iter().collect();
        for other in self.facts.items() {
            let r = &other.record;
            match r.kind {
                Kind::Turn if siblings(&item.record, r) => {
                    out.insert(other.id.clone());
                }
                Kind::Witness => {
                    let copy = inline_record(r, "copy");
                    let subject = RecordId::parse(&r.subject.key);
                    if subject.as_ref() == Some(record) {
                        out.extend(copy);
                    } else if copy.as_ref() == Some(record) {
                        out.extend(subject);
                    }
                }
                Kind::Fold => {
                    let versions = inline_records(r, "versions");
                    if versions.contains(record) {
                        out.extend(versions);
                    }
                }
                _ => {}
            }
        }
        out.retain(|r| r != record && !self.erased.contains(r));
        Ok(out)
    }

    /// The checks before the first step, and what the tombstone will list
    /// from what names the record now.
    fn plan(
        &self,
        record: &RecordId,
        why: &ErasureReason,
        derived: &[&mut dyn Derived],
    ) -> Result<Plan, VaultError> {
        let item = self.facts.by_id(record).ok_or(VaultError::UnknownRecord)?;
        if !matches!(item.record.content, Content::Blob { .. }) {
            return Err(VaultError::UnknownRecord);
        }
        if self.erased.contains(record) {
            return Err(VaultError::AlreadyErased);
        }
        check_roles(derived)?;
        if let Some(kept) = why.kept {
            self.check_kept(record, kept)?;
        }
        let seq = item.seq.0;
        let found = Found {
            attestations: !self.log.attestations(record.as_str())?.is_empty(),
            checkpoints: self.log.checkpoints()?.iter().any(|c| c.size >= seq),
            events: self
                .facts
                .items()
                .iter()
                .any(|other| other.id != *record && names(&other.record, record.as_str())),
            copies: self.matching_copies(record)?,
            kept: why.kept,
        };
        let plan = Plan {
            record: record.clone(),
            by: why.by.clone(),
            found,
        };
        // The tombstone the last step appends, checked now, with the
        // largest generation it can name and the last batch's time, so
        // that the profile cannot refuse it once content is gone.
        let at = format_millis(self.last);
        let generation = self.keys.generation.saturating_add(1);
        self.tombstone_of(&plan, &at, generation).seal()?;
        Ok(plan)
    }

    /// `wrong-key` when the map names another record by the key to keep,
    /// or when the map names the record by keys and the key is not one of
    /// them. The map holds every key of a live blob (section 9.1). A record
    /// the map names by no key, as after an erasure cut short once its
    /// data key was gone, keeps the key its caller names (reading 54).
    fn check_kept(&self, record: &RecordId, kept: IdemKey) -> Result<(), VaultError> {
        if self.map.get(&kept).is_some_and(|r| r != record) {
            return Err(VaultError::WrongKey);
        }
        let keys = self.map.keys_of(record);
        if !keys.is_empty() && !keys.contains(&kept) {
            return Err(VaultError::WrongKey);
        }
        Ok(())
    }

    /// Steps 1 to 5.
    pub(crate) fn remove(
        &mut self,
        plan: &Plan,
        recovery: &dyn RecoverySeal,
        derived: &mut [&mut dyn Derived],
        on: &dyn Fn(ErasureStep) -> bool,
    ) -> Result<(), VaultError> {
        let record = &plan.record;
        let blobs = self.dir.join(BLOBS);
        let folder = blob_folder(&self.dir, record);
        if on(ErasureStep::DataKeyDeleted) {
            self.delete_data_keys(&blobs, &folder, record)?;
            self.seams.faults.erasure(ErasureStep::DataKeyDeleted)?;
        }
        if on(ErasureStep::NextWritten) {
            self.change(recovery, !on(ErasureStep::KeyChanged))?;
        }
        if on(ErasureStep::Removed) {
            match fs::remove_dir_all(&folder) {
                // DELETE-OK(erasure: the erased record's blob, step 4)
                Ok(()) => self
                    .seams
                    .durable
                    .sync(&crate::open_for_sync(&blobs)?, &blobs)?,
                Err(err) if err.kind() == io::ErrorKind::NotFound => {}
                Err(err) => return Err(err.into()),
            }
            self.map.erase(record, plan.found.kept);
            for d in derived.iter_mut() {
                d.drop_record(record);
            }
            self.seams.faults.erasure(ErasureStep::Removed)?;
        }
        if on(ErasureStep::Resealed) {
            self.seal_map()?;
            for d in derived.iter() {
                let (seq, body) = d.snapshot();
                let file = seal_snapshot(
                    d.role(),
                    seq,
                    &body,
                    &self.keys.snapshot,
                    self.seams.entropy.as_mut(),
                )?;
                write_file(&self.dir, d.role(), &file, self.seams.durable.as_ref())?;
            }
            self.seams.faults.erasure(ErasureStep::Resealed)?;
        }
        Ok(())
    }

    /// Step 1: drop the data key of each blob file in the record's folder
    /// from the key file, written again at its generation, except a key
    /// whose blob id another record's folder also holds, as the start-up
    /// sweep keeps one (reading 48).
    fn delete_data_keys(
        &mut self,
        blobs: &Path,
        folder: &Path,
        record: &RecordId,
    ) -> Result<(), VaultError> {
        let elsewhere = blob_ids_elsewhere(blobs, record)?;
        let mut next = self.keys.clone();
        for id in blob_ids(folder)? {
            if !elsewhere.contains(&id) {
                next.data.remove(&id);
            }
        }
        self.rewrite(next)
    }

    /// Steps 2 and 3: a change of generation (section 13), which writes
    /// the next key file from the one step 1 wrote, so without the data
    /// key, and the erasure's fault point after step 2, the change's
    /// `RecoveryWritten`. Without step 3, the change stops there.
    fn change(
        &mut self,
        recovery: &dyn RecoverySeal,
        without_change: bool,
    ) -> Result<(), VaultError> {
        let seams = &mut self.seams;
        let mut during = During {
            faults: seams.faults.as_mut(),
            without_change,
            stopped: false,
        };
        let changed = rotate(
            &self.dir,
            seams.keys.as_mut(),
            seams.entropy.as_mut(),
            seams.durable.as_ref(),
            &mut during,
            recovery,
            |_| {},
        );
        match changed {
            Ok(next) => {
                self.keys = next;
                self.seams.faults.erasure(ErasureStep::KeyChanged)
            }
            Err(_) if during.stopped => Ok(()),
            Err(e) => Err(e),
        }
    }

    /// Step 6 (question 20): drop the log's writer, then open it again
    /// through the log's own open, `SqliteLog::open` on disk, so SQLite
    /// folds `log.db-wal` into `log.db` when its last connection closes.
    /// `foreign-file` before the writer is dropped when `store/` holds a
    /// name CER does not write. The vault is lost only when the writer
    /// cannot be opened again.
    pub(crate) fn reopen_writer(self) -> Result<Vault<L>, Box<Lost<L>>> {
        let store = self.dir.join(STORE);
        match only_names(&store, &STORE_FILES) {
            Ok(Ok(())) => {}
            Ok(Err(())) => return Err(Box::new((Some(self), VaultError::ForeignFile))),
            Err(e) => return Err(Box::new((Some(self), e))),
        }
        let Vault {
            dir,
            log,
            gate,
            keys,
            seams,
            last,
            map,
            hits,
            facts,
            erased,
            next,
            synced,
            restore,
            #[cfg(feature = "open-timing")]
            open_stages,
        } = self;
        let log = log
            .reopen(&store, gate.clock())
            .map_err(|e| Box::new((None, VaultError::from(e))))?;
        Ok(Vault {
            dir,
            log,
            gate,
            keys,
            seams,
            last,
            map,
            hits,
            facts,
            erased,
            next,
            synced,
            restore,
            #[cfg(feature = "open-timing")]
            open_stages,
        })
    }

    /// Step 7: the tombstone appended as a batch of its own, its `at` the
    /// reading the batch opens at, its generation the key file's now.
    /// Without the step, the tombstone is built and not appended.
    fn tombstone(&mut self, plan: Plan, append: bool) -> Result<Erasure, VaultError> {
        if !append {
            let at = format_millis(self.last);
            let tombstone = self.tombstone_of(&plan, &at, self.keys.generation);
            return Ok(Erasure {
                tombstone,
                receipt: None,
            });
        }
        let now: Timestamp = self.gate.open_past(Some(self.last))?;
        let tombstone = self.tombstone_of(&plan, &format_millis(now), self.keys.generation);
        let sealed = Sealed::of(&tombstone.to_record())?;
        let receipt = self
            .commit_opened(&[], &[sealed], &[])?
            .into_receipts()
            .pop();
        self.seams.faults.erasure(ErasureStep::Tombstoned)?;
        Ok(Erasure { tombstone, receipt })
    }

    fn tombstone_of(&self, plan: &Plan, at: &str, generation: u64) -> Tombstone {
        Tombstone::new(
            plan.record.clone(),
            &plan.by,
            at,
            generation,
            plan.found.clone(),
        )
    }
}

/// `bad-role` unless each derived store's role is one to 32 of `a`-`z`,
/// `0`-`9` and `-`, none of the vault's own names, and no other store's.
pub(crate) fn check_roles(derived: &[&mut dyn Derived]) -> Result<(), VaultError> {
    let mut seen = BTreeSet::new();
    for d in derived {
        let role = d.role();
        let name = (1..=32).contains(&role.len())
            && role
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !name || RESERVED.contains(&role) || !seen.insert(role) {
            return Err(VaultError::BadRole);
        }
    }
    Ok(())
}

/// Whether a turn is a sibling of a record: a version of the same reply,
/// with its client, session, turn key and prompt (capture contract,
/// reading 23). Only a turn carries a `prompt` set, so no turn is the
/// sibling of a record of another kind.
fn siblings(record: &Record, turn: &Record) -> bool {
    ["client", "session", "turn", "prompt"]
        .iter()
        .all(|f| record.data.get(f) == turn.data.get(f))
}

/// A record named by an inline field.
fn inline_record(r: &Record, field: &str) -> Option<RecordId> {
    match &r.content {
        Content::Inline(inline) => inline
            .get(field)
            .and_then(Data::as_text)
            .and_then(RecordId::parse),
        Content::Blob { .. } | Content::RuleSet(_) => None,
    }
}

/// The records an inline list names.
fn inline_records(r: &Record, field: &str) -> Vec<RecordId> {
    match &r.content {
        Content::Inline(inline) => inline
            .get(field)
            .and_then(Data::as_list)
            .unwrap_or(&[])
            .iter()
            .filter_map(Data::as_text)
            .filter_map(RecordId::parse)
            .collect(),
        Content::Blob { .. } | Content::RuleSet(_) => Vec::new(),
    }
}

/// Whether a record names an id: as its subject or one of a pair, or as a
/// string anywhere in its content or profile data. A `prev` names only
/// records of an inline kind, never a blob record.
fn names(r: &Record, id: &str) -> bool {
    let inline = match &r.content {
        Content::Inline(inline) => data_names(inline, id),
        Content::Blob { .. } | Content::RuleSet(_) => false,
    };
    r.subject.key.split(',').any(|k| k == id) || inline || data_names(&r.data, id)
}

fn data_names(d: &Data, id: &str) -> bool {
    match d {
        Data::Text(s) => s == id,
        Data::List(items) => items.iter().any(|i| data_names(i, id)),
        Data::Map(fields) => fields.values().any(|v| data_names(v, id)),
    }
}

/// The blob ids a folder holds as blob files; none when it is gone.
fn blob_ids(folder: &Path) -> Result<Vec<BlobId>, VaultError> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err.into()),
    };
    let mut out = Vec::new();
    for entry in entries {
        out.extend(entry?.file_name().to_str().and_then(BlobId::parse));
    }
    Ok(out)
}

/// The blob ids every other record folder under `blobs` holds.
fn blob_ids_elsewhere(blobs: &Path, record: &RecordId) -> Result<BTreeSet<BlobId>, VaultError> {
    let mut out = BTreeSet::new();
    for entry in fs::read_dir(blobs)? {
        let entry = entry?;
        let Some(other) = entry.file_name().to_str().and_then(record_of_folder) else {
            continue;
        };
        if other != record.as_str() && entry.file_type()?.is_dir() {
            out.extend(blob_ids(&entry.path())?);
        }
    }
    Ok(out)
}
