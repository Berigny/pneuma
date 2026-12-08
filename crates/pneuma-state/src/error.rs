//! What the fold refuses (contract, section 3.2), each with a stable
//! kebab-case code (foundation 4.7). Messages carry codes, seqs, ids and
//! field names, never content.

use std::fmt;

use pneuma_profile::Seq;

/// Why the fold refuses an item or a call, in the order of the contract's
/// Refusal table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum StateError {
    /// The seq is not one above the head, or `received_at` is before the
    /// item before's.
    #[error("seq-order")]
    SeqOrder,
    /// The record fails CER's check or the profile check, or its id is not
    /// its seal or is logged already.
    #[error("bad-record")]
    BadRecord,
    /// A field names no logged record of the kinds it takes, or a use names
    /// no used record.
    #[error("unknown-record")]
    UnknownRecord,
    /// A use whose reply is not a record of the use's write batch, or a
    /// witness neither of whose two turns is.
    #[error("outside-batch")]
    OutsideBatch,
    /// A decide builder refuses the batch the item makes.
    #[error("refused-batch")]
    RefusedBatch,
    /// A shipped set's run fails, or gives what the fold cannot read.
    #[error("run-failed")]
    RunFailed,
    /// `due_events` with a period other than the head's, or on an empty
    /// fold.
    #[error("bad-period")]
    BadPeriod,
}

impl StateError {
    /// The seven, in the order of the contract's table.
    pub const ALL: [StateError; 7] = [
        StateError::SeqOrder,
        StateError::BadRecord,
        StateError::UnknownRecord,
        StateError::OutsideBatch,
        StateError::RefusedBatch,
        StateError::RunFailed,
        StateError::BadPeriod,
    ];

    /// The stable code.
    pub fn code(self) -> &'static str {
        match self {
            StateError::SeqOrder => "seq-order",
            StateError::BadRecord => "bad-record",
            StateError::UnknownRecord => "unknown-record",
            StateError::OutsideBatch => "outside-batch",
            StateError::RefusedBatch => "refused-batch",
            StateError::RunFailed => "run-failed",
            StateError::BadPeriod => "bad-period",
        }
    }
}

/// An item or a call the fold refuses: the code, the seq of the item or of
/// the head it was refused at, when there is one, and what was wrong, in
/// codes, ids and field names only. A refused item leaves the fold as it
/// was (contract, reading 3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The code.
    pub error: StateError,
    /// The item's seq, or the head's for a call.
    pub seq: Option<Seq>,
    /// What was wrong.
    pub detail: String,
}

impl Refusal {
    pub(crate) fn at(error: StateError, seq: u64, detail: impl Into<String>) -> Refusal {
        Refusal {
            error,
            seq: Some(Seq(seq)),
            detail: detail.into(),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.seq {
            Some(seq) => write!(f, "{} at seq {seq}: {}", self.error, self.detail),
            None => write!(f, "{}: {}", self.error, self.detail),
        }
    }
}

impl std::error::Error for Refusal {}
