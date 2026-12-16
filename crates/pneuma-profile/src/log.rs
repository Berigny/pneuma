//! The fact log (contract section 11; foundation 2.4): the sequence of
//! `(seq, received_at, id, record)` in log order that every derived value
//! is a pure function of, read as of a seq.

use std::collections::BTreeMap;

use pneuma_evidence::time::Timestamp;

use crate::clock::{instant, Seq};
use crate::error::ProfileError;
use crate::record::{seal, Record, RecordId};

/// One record of the log: CER's seq and `received_at`, the id `seal`
/// gives, and the record as `check_profile` returns it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogItem {
    /// Its position in CER's log.
    pub seq: Seq,
    /// When CER received it.
    pub received_at: Timestamp,
    /// Its id.
    pub id: RecordId,
    /// The record.
    pub record: Record,
}

impl LogItem {
    /// The item of a record at a seq, its id from [`seal`]; a record that
    /// does not seal is refused.
    pub fn new(seq: Seq, received_at: Timestamp, record: Record) -> Result<LogItem, ProfileError> {
        let (id, _) = seal(&record)?;
        Ok(LogItem {
            seq,
            received_at,
            id,
            record,
        })
    }
}

/// The log as a pure crate reads it. Only `pneuma-vault` reads CER; every
/// other crate takes this.
pub trait FactLog {
    /// Every item at or before `seq`, in log order.
    fn upto(&self, seq: Seq) -> &[LogItem];
    /// The item of a record id, if the log holds it.
    fn by_id(&self, id: &RecordId) -> Option<&LogItem>;
}

/// A fact log in memory, for tests and scripted logs.
#[derive(Clone, Debug, Default)]
pub struct MemFactLog {
    items: Vec<LogItem>,
    ids: BTreeMap<RecordId, usize>,
}

impl MemFactLog {
    /// An empty log.
    pub fn new() -> MemFactLog {
        MemFactLog::default()
    }

    /// Appends an item. Refused, leaving the log as it was: a seq not after
    /// the last item's, a `received_at` before the last item's (CER's never
    /// goes back; compared as the instants they add up to, so a `nanos` of a
    /// second or more carries as it does for [`crate::period_of`]), an id
    /// the log already holds, or an id that is not the record's own.
    pub fn push(&mut self, item: LogItem) -> Result<(), ProfileError> {
        if let Some(last) = self.items.last() {
            if item.seq <= last.seq {
                return Err(ProfileError::SeqNotAfter {
                    seq: item.seq,
                    last: last.seq,
                });
            }
            if instant(item.received_at) < instant(last.received_at) {
                return Err(ProfileError::ReceivedBefore { seq: item.seq });
            }
        }
        if self.ids.contains_key(&item.id) {
            return Err(ProfileError::DuplicateId { id: item.id });
        }
        if seal(&item.record)?.0 != item.id {
            return Err(ProfileError::IdMismatch { seq: item.seq });
        }
        self.ids.insert(item.id.clone(), self.items.len());
        self.items.push(item);
        Ok(())
    }

    /// Every item, in log order.
    pub fn items(&self) -> &[LogItem] {
        &self.items
    }
}

impl FactLog for MemFactLog {
    fn upto(&self, seq: Seq) -> &[LogItem] {
        let end = self.items.partition_point(|item| item.seq <= seq);
        &self.items[..end]
    }

    fn by_id(&self, id: &RecordId) -> Option<&LogItem> {
        self.ids.get(id).map(|&i| &self.items[i])
    }
}
