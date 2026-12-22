//! The fact log (contract section 11; foundation 2.4): the sequence of
//! `(seq, received_at, id, record)` in log order that every derived value
//! is a pure function of, read as of a seq.

use std::collections::BTreeMap;

use pneuma_evidence::json::Value;
use pneuma_evidence::object::Checked;
use pneuma_evidence::time::Timestamp;

use crate::clock::{instant, Seq};
use crate::error::ProfileError;
use crate::record::{seal, to_object, Record, RecordId};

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

/// An item whose record's object is a stored object CER's check accepted
/// under the item's id, for a reader of stored objects such as the vault's
/// open. That reader has passed the stored bytes through
/// `pneuma_evidence::object::check`, which computed their id, and the
/// object through [`check_profile`], and took the record from it. The
/// record's object equal to that object, but for the order of members,
/// then has the same canonical bytes and so the same id, and it passed the
/// checks [`seal`] repeats. So making one compares two objects where
/// [`MemFactLog::push`] seals the record, and can be done for many items
/// at once before they are pushed in order. A record whose object would
/// fail those checks is the reader's to refuse before this.
///
/// [`check_profile`]: crate::check_profile
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadItem(LogItem);

impl ReadItem {
    /// The item, when `checked` is the stored object its record was read
    /// from: its id is the item's, and its members are the record's
    /// object's, `id` aside, in any order. Otherwise the item is given
    /// back, which [`MemFactLog::push`] would refuse with
    /// [`ProfileError::IdMismatch`] or CER's own refusal.
    pub fn new(item: LogItem, checked: &Checked) -> Result<ReadItem, Box<LogItem>> {
        let read = match (to_object(&item.record), &checked.value) {
            (Value::Object(read), Value::Object(stored)) => {
                checked.id == item.id.as_str()
                    && read.len() + 1 == stored.len()
                    && stored.iter().any(|(key, _)| key == "id")
                    && read.iter().all(|(key, read)| {
                        key != "id"
                            && stored
                                .iter()
                                .find(|(other, _)| other == key)
                                .is_some_and(|(_, stored)| same(read, stored))
                    })
            }
            _ => false,
        };
        if !read {
            return Err(Box::new(item));
        }
        Ok(ReadItem(item))
    }

    /// The item.
    pub fn item(&self) -> &LogItem {
        &self.0
    }
}

/// Whether two values are equal but for the order of their objects'
/// members, which canonical bytes do not keep: so whether their canonical
/// bytes are equal, `a`'s keys being distinct, as [`to_object`] gives
/// them; with as many members each, every key of `a` found in `b` leaves
/// `b` no other. Numbers compare as the values they are, which is how the
/// canonical form writes them. In [`ReadItem::new`], the stored object has
/// one member more, its `id`, which the record's object lacks.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter().all(|(key, a)| {
                    b.iter()
                        .find(|(other, _)| other == key)
                        .is_some_and(|(_, b)| same(a, b))
                })
        }
        _ => a == b,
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
        self.admit(&item)?;
        if seal(&item.record)?.0 != item.id {
            return Err(ProfileError::IdMismatch { seq: item.seq });
        }
        self.ids.insert(item.id.clone(), self.items.len());
        self.items.push(item);
        Ok(())
    }

    /// Appends an item read from a stored object, refused as [`Self::push`]
    /// refuses for the seq, the time and an id already held. Its id was
    /// checked when the [`ReadItem`] was made.
    pub fn push_read(&mut self, item: ReadItem) -> Result<(), ProfileError> {
        let ReadItem(item) = item;
        self.admit(&item)?;
        self.ids.insert(item.id.clone(), self.items.len());
        self.items.push(item);
        Ok(())
    }

    /// The refusals [`Self::push`] and [`Self::push_read`] share: the seq,
    /// the time and the id already held.
    fn admit(&self, item: &LogItem) -> Result<(), ProfileError> {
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
            return Err(ProfileError::DuplicateId {
                id: item.id.clone(),
            });
        }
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
