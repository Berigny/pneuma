//! Hit verification's open-time check (contract section 11): one CER
//! inclusion proof against the newest checkpoint, then the entries after it
//! checked along their hash chain, each entry's verdict kept in memory.

use std::collections::BTreeMap;

use pneuma_log::{Entry, Kind};
use pneuma_store::{prove, CheckpointInfo, Head, LogRead, StoreError};

/// What the open-time check found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenCheck {
    /// The size of the newest checkpoint at open, if there was one.
    pub checkpoint: Option<u64>,
    /// Whether the stored entries give that checkpoint's signed root; true
    /// when there is no checkpoint.
    pub root: bool,
    /// The first seq at which the chain after the checkpoint broke, if it
    /// did: from there on, no entry is verified.
    pub broken: Option<u64>,
    /// The entries after the checkpoint (the unsigned tail).
    pub tail: u64,
}

/// Each entry's verdict, each object entry's seq by its ref, and the tip
/// of the chain the next entry must link to.
#[derive(Debug, Default)]
pub(crate) struct Hits {
    pub(crate) check: OpenCheck,
    pub(crate) checkpoint: Option<CheckpointInfo>,
    verdicts: BTreeMap<u64, bool>,
    objects: BTreeMap<String, u64>,
    tip: Option<String>,
    /// A line gave no record: no entry, or an object entry whose stored
    /// bytes are missing or fail their checks (reading 25).
    lost: bool,
}

impl Hits {
    /// The check at open: the newest checkpoint's inclusion proof of its
    /// first entry, which reads every leaf up to its size, checks that the
    /// stored entries give its root, and checks its signature. Any refusal
    /// leaves every entry it covers unverified.
    pub(crate) fn open(log: &dyn LogRead) -> Result<Hits, StoreError> {
        let mut hits = Hits::default();
        if let Some(c) = log.checkpoints()?.pop() {
            hits.check.checkpoint = Some(c.size);
            hits.check.root =
                prove::inclusion(log, 1, c.size).is_ok_and(|proof| proof.checkpoint.is_some());
            if hits.check.root {
                hits.checkpoint = Some(c);
            }
        } else {
            hits.check.root = true;
        }
        Ok(hits)
    }

    /// Take the entry at `seq`, or None when its line holds no valid
    /// entry. An entry the checkpoint covers is verified when its root
    /// was; after it, each entry is verified while the chain holds: its
    /// `prev` is the hash of the entry before (the log id for the first).
    /// Its seq and log are in that hash, so the next link, or the head's
    /// entry hash for the last entry, checks them. At the first link that
    /// fails, both its entries and every later one are unverified.
    /// `hash` is the entry's own [`Entry::hash`], which the reader works
    /// out with the rest of the line.
    pub(crate) fn push(&mut self, seq: u64, entry: Option<(&Entry, String)>, log_id: &str) {
        let (entry, hash) = entry.unzip();
        let size = self.check.checkpoint.unwrap_or(0);
        let verdict = if seq <= size {
            self.check.root
        } else {
            self.check.tail += 1;
            let prev = self.tip.as_deref().unwrap_or(log_id);
            if self.check.broken.is_none() && entry.is_none_or(|e| e.prev != prev) {
                self.check.broken = Some(seq);
                if seq > size + 1 {
                    self.unverify_last();
                }
            }
            self.check.broken.is_none()
        };
        self.verdicts.insert(seq, verdict);
        self.tip = hash;
        if let Some(e) = entry.filter(|e| e.kind == Kind::Object) {
            self.objects.insert(e.reference.clone(), seq);
        }
    }

    /// After the last entry, which is always in the tail since a
    /// checkpoint's own entries follow the entries it covers: its hash must
    /// be the head's entry hash, or the chain breaks at it.
    pub(crate) fn end(&mut self, head: &Head) {
        if self.check.broken.is_none() && self.tip.as_deref() != Some(head.entry_hash.as_str()) {
            self.check.broken = Some(head.seq);
            self.unverify_last();
        }
    }

    fn unverify_last(&mut self) {
        if let Some(mut last) = self.verdicts.last_entry() {
            *last.get_mut() = false;
        }
    }

    /// A line that gives no record, which the vault reads as damage.
    pub(crate) fn lose(&mut self) {
        self.lost = true;
    }

    /// Whether the check found any damage: the stored entries do not give
    /// the checkpoint's root, the chain broke, or a line gave no record.
    /// The start-up sweep removes nothing then (contract section 8.5).
    pub(crate) fn damaged(&self) -> bool {
        self.lost || !self.check.root || self.check.broken.is_some()
    }

    /// Whether the entries checked for this open still give the requested
    /// head, including every line up to it.
    pub(crate) fn checked_head(&self, head: &Head) -> bool {
        !self.damaged()
            && self.tip.as_deref() == Some(head.entry_hash.as_str())
            && u64::try_from(self.verdicts.len()).ok() == Some(head.seq)
    }

    /// Whether an object entry names this ref: the record is held.
    pub(crate) fn holds(&self, reference: &str) -> bool {
        self.objects.contains_key(reference)
    }

    /// The seq of the object entry with this ref, and whether it is
    /// verified.
    pub(crate) fn object(&self, reference: &str) -> Option<(u64, bool)> {
        let &seq = self.objects.get(reference)?;
        Some((seq, self.verdicts.get(&seq) == Some(&true)))
    }
}
