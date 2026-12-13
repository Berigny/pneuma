//! The crate's errors, each with a stable kebab-case code (foundation 4.7),
//! and the refusals a query gets as a value (contract, sections 3 and 7).
//! A message holds codes and field names only, never a query's words or a
//! record's text.

use pneuma_vault::VaultError;

/// Why recall could not answer: something wrong with its inputs or below
/// it, never with the query, which is refused as a value ([`Refusal`]).
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RecallError {
    /// A log item at or before the last seq the index applied.
    #[error("seq-order")]
    SeqOrder,
    /// The index and the state are folded to different seqs.
    #[error("not-in-step")]
    NotInStep,
    /// The caller's client, scope or session is not in the profile's form.
    #[error("bad-caller")]
    BadCaller,
    /// The recall set's builder refused the batch plain code built: its
    /// problems, as codes and pointers.
    #[error("batch: {0}")]
    Batch(String),
    /// The shipped sets did not load, or the run gave no decision: the
    /// decide crate's code.
    #[error("decide: {0}")]
    Decide(&'static str),
    /// The vault refused a check of a hit.
    #[error("vault: {0}")]
    Vault(VaultError),
    /// The text source could not give a record's parts.
    #[error("texts")]
    Texts,
}

impl RecallError {
    /// The codes, in the order of the variants.
    pub const CODES: [&'static str; 7] = [
        "seq-order",
        "not-in-step",
        "bad-caller",
        "batch",
        "decide",
        "vault",
        "texts",
    ];

    /// The stable code.
    pub fn code(&self) -> &'static str {
        match self {
            RecallError::SeqOrder => "seq-order",
            RecallError::NotInStep => "not-in-step",
            RecallError::BadCaller => "bad-caller",
            RecallError::Batch(_) => "batch",
            RecallError::Decide(_) => "decide",
            RecallError::Vault(_) => "vault",
            RecallError::Texts => "texts",
        }
    }
}

impl From<VaultError> for RecallError {
    fn from(e: VaultError) -> RecallError {
        RecallError::Vault(e)
    }
}

impl From<pneuma_decide::DecideError> for RecallError {
    fn from(e: pneuma_decide::DecideError) -> RecallError {
        RecallError::Decide(e.code())
    }
}

/// Why a query is refused before any search (contract, section 3.2): a
/// value the caller gets back, `why_not` in the tool's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Refusal {
    /// `limit` is 0.
    LimitZero,
    /// `limit` is above 20.
    LimitAbove20,
    /// `cites` is not a decimal string.
    BadCites,
    /// `cites` is above 16.
    CitesAbove16,
}

impl Refusal {
    /// The four, in the order a query's members are checked.
    pub const ALL: [Refusal; 4] = [
        Refusal::LimitZero,
        Refusal::LimitAbove20,
        Refusal::BadCites,
        Refusal::CitesAbove16,
    ];

    /// The stable code, as `why_not` names it.
    pub fn code(self) -> &'static str {
        match self {
            Refusal::LimitZero => "limit-zero",
            Refusal::LimitAbove20 => "limit-above-20",
            Refusal::BadCites => "bad-cites",
            Refusal::CitesAbove16 => "cites-above-16",
        }
    }
}
