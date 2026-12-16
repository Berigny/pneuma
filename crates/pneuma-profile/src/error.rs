//! The crate's one error type, with stable kebab-case codes (foundation
//! 4.7). Messages carry codes, pointers, seqs and ids, never content.

use crate::check::Problem;
use crate::clock::Seq;
use crate::record::RecordId;

/// Why a record, a key or a log item was refused.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProfileError {
    /// CER's own object check refused the record's object.
    #[error("object: {}", .0.code)]
    Object(pneuma_evidence::Error),
    /// The profile check found these problems.
    #[error("profile: {}", list(.0))]
    Problems(Vec<Problem>),
    /// An id key shorter than 32 bytes.
    #[error("short-key")]
    ShortKey,
    /// A witness hash that is not 32 bytes.
    #[error("bad-witness-hash")]
    BadWitnessHash,
    /// A field of the idempotency key's message of 2^32 bytes or more,
    /// whose length four bytes cannot hold.
    #[error("field-too-long")]
    FieldTooLong,
    /// A log item whose seq is not after the last item's.
    #[error("seq-not-after: {seq} after {last}")]
    SeqNotAfter {
        /// The item's seq.
        seq: Seq,
        /// The last item's seq.
        last: Seq,
    },
    /// A log item received before the last item.
    #[error("received-before: seq {seq}")]
    ReceivedBefore {
        /// The item's seq.
        seq: Seq,
    },
    /// A log item whose id the log already holds.
    #[error("duplicate-id: {id}")]
    DuplicateId {
        /// The id.
        id: RecordId,
    },
    /// A log item whose id is not its record's.
    #[error("id-mismatch: seq {seq}")]
    IdMismatch {
        /// The item's seq.
        seq: Seq,
    },
}

impl ProfileError {
    /// The stable code.
    pub fn code(&self) -> &'static str {
        match self {
            ProfileError::Object(_) => "object",
            ProfileError::Problems(_) => "profile",
            ProfileError::ShortKey => "short-key",
            ProfileError::BadWitnessHash => "bad-witness-hash",
            ProfileError::FieldTooLong => "field-too-long",
            ProfileError::SeqNotAfter { .. } => "seq-not-after",
            ProfileError::ReceivedBefore { .. } => "received-before",
            ProfileError::DuplicateId { .. } => "duplicate-id",
            ProfileError::IdMismatch { .. } => "id-mismatch",
        }
    }
}

fn list(problems: &[Problem]) -> String {
    problems
        .iter()
        .map(Problem::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}
