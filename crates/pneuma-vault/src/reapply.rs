//! Erasure across a restore (contract section 17): a vault opened with the
//! newest anchor file the person kept compares its log with the file
//! before it reads anything else. A log that ends before the file's size,
//! or lacks a tombstone the file lists, is behind it, as a vault restored
//! from a backup made before an erasure is; each erasure it lacks is
//! re-applied from the file's tombstone alone, by the erasure's own steps,
//! and the tombstone is written again with an `erasure-reapplied` event
//! that names it, before the log is read into memory. Each withdrawal or
//! restore by the person that a `pneuma-anchor/2` file lists and the log
//! lacks is written again too, byte for byte (reading 81). A vault opened
//! with no anchor file, or with one that cannot show what it lacks, says
//! that its restore cannot be checked.

use std::collections::BTreeSet;
use std::path::Path;

use evidence_log::clock::format_millis;
use evidence_store::{Clock, Item, LogRead};
use pneuma_profile::{
    check_profile, Actor, Content, Data, Kind, Record, RecordId, Subject, SubjectType,
};

use crate::anchor_file::{
    check_anchor_file, erasure_lines, AnchorFile, AnchorMismatch, AnchorTombstone, AnchorVerdict,
};
use crate::custody::{BatchStep, RecoverySeal};
use crate::erasure::{check_roles, Derived, ErasureStep, Found, Plan};
use crate::error::VaultError;
use crate::ledger::{Ledger, STORE_FILES};
use crate::vault::{head_received, only_names, RuleRecords, Sealed, Seams, Vault, STORE};

/// Why a restore cannot be checked (contract section 17.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unchecked {
    /// The vault was opened with no anchor file.
    NoAnchor,
    /// The file is not this log's: another log id, or a signature line,
    /// checkpoint or listed tombstone that does not hold. Nothing in it is
    /// used.
    Foreign(AnchorMismatch),
    /// The file is a `pneuma-anchor/0` file, which lists no tombstones:
    /// its verdict, which cannot show an erasure undone.
    Unlisted(AnchorVerdict),
    /// The file is older than the log's last erasure: its verdict, and the
    /// seq of the last tombstone, past the file's size.
    Older {
        /// The file's verdict against the log.
        verdict: AnchorVerdict,
        /// The seq of the log's last tombstone.
        erasure: u64,
    },
}

/// One erasure re-applied from an anchor file's tombstone (contract
/// section 17.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reapplied {
    /// The tombstone's id, the same as in the anchored log.
    pub tombstone: RecordId,
    /// The record it erases.
    pub record: RecordId,
    /// The tombstone's seq in the anchored log, as the file lists it.
    pub anchored: u64,
    /// Its seq in this log, where it was written again.
    pub seq: u64,
    /// The id of the `erasure-reapplied` event written with it.
    pub event: RecordId,
}

/// The person's withdrawals and restores a log behind its anchor file
/// lacked (reading 81).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActsAgain {
    /// The file lists the person's acts, `pneuma-anchor/2`: the ids of
    /// those the log lacked and whose record it holds, written again byte
    /// for byte, in their seq order in the anchored log, as one batch after
    /// the erasures re-applied.
    Written(Vec<RecordId>),
    /// The file lists no acts, `pneuma-anchor/1`: a withdrawal or restore
    /// the person made after the backup cannot be restored.
    Unlisted,
}

/// What a vault found when it compared its log with an anchor file at
/// start-up (contract section 17).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RestoreCheck {
    /// The log holds every tombstone the file lists and does not end
    /// before its size: the file's verdict.
    Checked(AnchorVerdict),
    /// The log was behind the file: each erasure it lacked whose record it
    /// held was re-applied, in seq order; the verdict is the file's
    /// against the log after, which re-applying does not make hold, so it
    /// stays the notice that the log was rolled back. A later start-up
    /// with the same file finds the log behind again while it ends before
    /// the file's size, re-applying nothing, and after that
    /// [`RestoreCheck::Checked`] with the same mismatch.
    Behind {
        /// The file's verdict after the re-application.
        verdict: AnchorVerdict,
        /// The erasures re-applied.
        reapplied: Vec<Reapplied>,
        /// The person's acts written again, or that none can be.
        acts: ActsAgain,
    },
    /// The restore cannot be checked.
    Unchecked(Unchecked),
}

impl RestoreCheck {
    /// Whether the check ran: false only for [`RestoreCheck::Unchecked`].
    pub fn checked(&self) -> bool {
        !matches!(self, RestoreCheck::Unchecked(_))
    }
}

/// What the start-up's comparison decided, before any step.
enum Compared {
    /// Nothing to re-apply: the check as it stands.
    Done(RestoreCheck),
    /// Behind: these tombstones to re-apply, each with its record and the
    /// record it erases; and the acts to write again, each with its record,
    /// or none when the file lists no acts.
    Behind(
        Vec<(AnchorTombstone, Record, RecordId)>,
        Option<Vec<(AnchorTombstone, Record)>>,
    ),
}

impl<L: Ledger> Vault<L> {
    /// Open the vault in `dir` as [`Vault::open`] does, with the newest
    /// anchor file the person kept (contract section 17): before the log
    /// is read into memory, the file is checked against the log, and each
    /// erasure the log lacks whose record it holds is re-applied from the
    /// file's tombstone alone, in seq order, by the erasure's first six
    /// steps under `recovery`, with each derived store the caller keeps,
    /// then the tombstone written again, byte for byte, with an
    /// `erasure-reapplied` event, as one batch. Every fault point of an
    /// erasure stops it as it stops an erasure; opening again with the file
    /// finishes it. [`Vault::restore_check`] gives what was found.
    #[allow(clippy::too_many_arguments)]
    pub fn open_with_anchor_file(
        dir: &Path,
        seams: Seams,
        clock: Box<dyn Clock>,
        rules: RuleRecords<'_>,
        anchor: &AnchorFile,
        recovery: &dyn RecoverySeal,
        derived: &mut [&mut dyn Derived],
    ) -> Result<Vault<L>, VaultError> {
        check_roles(derived)?;
        let store = dir.join(STORE);
        only_names(&store, &STORE_FILES)?.map_err(|()| VaultError::ForeignFile)?;
        let gate = crate::gate::Gate::new(clock);
        let log = L::open(&store, gate.clock())?;
        Vault::start(
            dir.to_path_buf(),
            seams,
            gate,
            log,
            rules,
            Some((anchor, recovery, derived)),
        )
    }

    /// What the start-up found when it compared the log with an anchor
    /// file: [`Unchecked::NoAnchor`] for a vault opened without one.
    pub fn restore_check(&self) -> &RestoreCheck {
        &self.restore
    }

    /// The comparison and re-application, run before the log is read into
    /// memory: only the log's lines and objects are read, and no blob.
    pub(crate) fn check_restore(
        mut self,
        anchor: &AnchorFile,
        recovery: &dyn RecoverySeal,
        derived: &mut [&mut dyn Derived],
    ) -> Result<Vault<L>, VaultError> {
        let (reapply, acts) = match compare(&self.log, anchor)? {
            Compared::Done(check) => {
                self.restore = check;
                return Ok(self);
            }
            Compared::Behind(reapply, acts) => (reapply, acts),
        };
        let mut reapplied = Vec::new();
        for (tombstone, record, erased) in reapply {
            let (vault, done) =
                self.reapply(&tombstone, &record, erased, anchor, recovery, derived)?;
            self = vault;
            reapplied.push(done);
        }
        let acts = match acts {
            Some(acts) => ActsAgain::Written(self.write_acts_again(&acts)?),
            None => ActsAgain::Unlisted,
        };
        self.restore = RestoreCheck::Behind {
            verdict: check_anchor_file(&self.log, anchor),
            reapplied,
            acts,
        };
        Ok(self)
    }

    /// The acts a log behind its file lacked, each sealed again from its
    /// record, which must give its id, committed as one batch opened past
    /// the last batch's `received_at`, then the log synced, with a batch's
    /// fault points after each step. None to write writes nothing.
    fn write_acts_again(
        &mut self,
        acts: &[(AnchorTombstone, Record)],
    ) -> Result<Vec<RecordId>, VaultError> {
        if acts.is_empty() {
            return Ok(Vec::new());
        }
        let mut sealed = Vec::with_capacity(acts.len());
        for (line, record) in acts {
            let s = Sealed::of(record)?;
            if s.id.as_str() != line.id {
                return Err(VaultError::Record);
            }
            sealed.push(s);
        }
        self.gate.open_past(Some(self.last))?;
        let items: Vec<Item<'_>> = sealed
            .iter()
            .map(|s| Item::Object {
                bytes: &s.bytes,
                if_heads: None,
            })
            .collect();
        self.log.commit(&items)?;
        self.last = head_received(&self.log)?;
        self.seams.faults.batch(BatchStep::Committed)?;
        self.sync_log()?;
        self.seams.faults.batch(BatchStep::Synced)?;
        Ok(sealed.into_iter().map(|s| s.id).collect())
    }

    /// One erasure re-applied: steps 1 to 6 as an erasure runs them, then
    /// the tombstone and its event as one batch.
    fn reapply(
        mut self,
        tombstone: &AnchorTombstone,
        record: &Record,
        erased: RecordId,
        anchor: &AnchorFile,
        recovery: &dyn RecoverySeal,
        derived: &mut [&mut dyn Derived],
    ) -> Result<(Vault<L>, Reapplied), VaultError> {
        let plan = Plan {
            record: erased.clone(),
            by: String::new(),
            // The map is empty until the log is read, which adds the kept
            // key back from the tombstone, so the erasure keeps no key.
            found: Found::default(),
        };
        self.remove(&plan, recovery, derived, &|_| true)?;
        let mut v = self.reopen_writer().map_err(|lost| lost.1)?;
        v.seams.faults.erasure(ErasureStep::LogReopened)?;
        let done = v.write_again(tombstone, record, erased, anchor.size)?;
        v.seams.faults.erasure(ErasureStep::Tombstoned)?;
        Ok((v, done))
    }

    /// The tombstone, sealed again from its record, which must give its
    /// id, and the event naming it, committed as one batch opened past the
    /// last batch's `received_at`, then the log synced, with a batch's
    /// fault points after each. The new lines are not read: the start-up
    /// reads the whole log after.
    fn write_again(
        &mut self,
        tombstone: &AnchorTombstone,
        record: &Record,
        erased: RecordId,
        size: u64,
    ) -> Result<Reapplied, VaultError> {
        let sealed = Sealed::of(record)?;
        if sealed.id.as_str() != tombstone.id {
            return Err(VaultError::Record);
        }
        let now = self.gate.open_past(Some(self.last))?;
        let event = Sealed::of(&reapplied_event(
            &sealed.id,
            tombstone.seq,
            size,
            &format_millis(now),
        ))?;
        let items = [&sealed, &event].map(|s| Item::Object {
            bytes: &s.bytes,
            if_heads: None,
        });
        let receipts = self.log.commit(&items)?;
        self.last = head_received(&self.log)?;
        self.seams.faults.batch(BatchStep::Committed)?;
        self.sync_log()?;
        self.seams.faults.batch(BatchStep::Synced)?;
        Ok(Reapplied {
            tombstone: sealed.id,
            record: erased,
            anchored: tombstone.seq,
            seq: receipts.first().map_or(0, |r| r.seq),
            event: event.id,
        })
    }
}

/// The `erasure-reapplied` event of a tombstone written again: its subject
/// the tombstone, its actor the ingester, its `at` the batch's time, and
/// inline the tombstone's seq in the anchored log and the file's size.
pub fn reapplied_event(tombstone: &RecordId, seq: u64, size: u64, at: &str) -> Record {
    Record {
        kind: Kind::ErasureReapplied,
        subject: Subject {
            kind: SubjectType::Record,
            key: tombstone.as_str().to_string(),
        },
        actor: Actor::Service,
        at: at.to_string(),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("seq", Data::decimal(seq)),
            ("size", Data::decimal(size)),
        ])),
        data: Data::map(Vec::<(String, Data)>::new()),
    }
}

/// The file against the log, read from the log's lines and objects alone
/// (contract section 17.2): another log's file, or one whose signature or
/// tombstones do not hold, is foreign; a `pneuma-anchor/0` file is
/// unlisted; a log that ends before the file's size, or lacks a listed
/// tombstone or act, is behind, and each such tombstone whose record the
/// log holds as a blob record no tombstone in the log names is to be
/// re-applied, and each such act whose record the log holds and no
/// erasure names is to be written again (reading 81); a file that holds
/// against the log but is older than its last tombstone is older;
/// otherwise the file's verdict, which for a log rolled back before and
/// written on since is a mismatch.
fn compare(log: &dyn LogRead, anchor: &AnchorFile) -> Result<Compared, VaultError> {
    let verdict = check_anchor_file(log, anchor);
    let unchecked = |why| Ok(Compared::Done(RestoreCheck::Unchecked(why)));
    if let AnchorVerdict::Mismatch(m @ (AnchorMismatch::LogId | AnchorMismatch::Signature)) =
        verdict
    {
        return unchecked(Unchecked::Foreign(m));
    }
    let Some(listed) = &anchor.tombstones else {
        return unchecked(Unchecked::Unlisted(verdict));
    };
    let head = log.head()?.seq;
    let lines = erasure_lines(log, head)?;
    let mut erased: BTreeSet<RecordId> = lines
        .iter()
        .filter_map(|l| check_profile(&l.object).ok())
        .filter_map(|r| RecordId::parse(&r.subject.key))
        .collect();
    let mut behind = head < anchor.size;
    let mut reapply = Vec::new();
    for t in listed {
        if log.object(&t.id)?.is_some() {
            continue;
        }
        behind = true;
        let Some((record, target)) = t.record().zip(t.erases()) else {
            continue;
        };
        if holds_blob_record(log, &target)? && erased.insert(target.clone()) {
            reapply.push((t.clone(), record, target));
        }
    }
    let mut again = Vec::new();
    for a in anchor.acts.iter().flatten() {
        if log.object(&a.id)?.is_some() {
            continue;
        }
        behind = true;
        let Some(record) = a.act() else {
            continue;
        };
        // An act on a record the log does not hold, or on one erased, in
        // the log or by a re-applied erasure, has nothing to change.
        let Some(named) = RecordId::parse(&record.subject.key) else {
            continue;
        };
        if !erased.contains(&named) && log.object(named.as_str())?.is_some() {
            again.push((a.clone(), record));
        }
    }
    if behind {
        return Ok(Compared::Behind(
            reapply,
            anchor.acts.as_ref().map(|_| again),
        ));
    }
    match lines.last() {
        Some(last) if verdict.holds() && last.seq > anchor.size => unchecked(Unchecked::Older {
            verdict,
            erasure: last.seq,
        }),
        _ => Ok(Compared::Done(RestoreCheck::Checked(verdict))),
    }
}

/// Whether the log holds a record of this id whose content is a blob.
fn holds_blob_record(log: &dyn LogRead, record: &RecordId) -> Result<bool, VaultError> {
    let Some(held) = log.object(record.as_str())? else {
        return Ok(false);
    };
    let value =
        evidence_core::json::parse(held.bytes.as_bytes()).map_err(|_| VaultError::Store("S_IO"))?;
    Ok(matches!(
        check_profile(&value),
        Ok(r) if matches!(r.content, Content::Blob { .. })
    ))
}
