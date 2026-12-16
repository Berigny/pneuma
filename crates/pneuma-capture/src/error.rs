//! What the capturer refuses, each with a stable kebab-case code
//! (foundation 4.7; contract section 7). Messages carry codes and names,
//! never captured bytes.

use pneuma_state::StateError;
use pneuma_vault::VaultError;

/// A refusal of the capturer or of `build_batch`.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CaptureError {
    /// A hook tool name of no kind, or a kind the evidence set does not
    /// list.
    #[error("unknown-tool")]
    UnknownTool,
    /// A record the profile refuses, a stored part longer than a
    /// four-byte length holds, a batch whose refs do not hold, a person's
    /// id that is not one, an edit, a paste or an act with no person set,
    /// an act or a flag naming a record the fold does not grade, or a
    /// clearing, withdrawal or restore with records `with` it.
    #[error("record")]
    Record,
    /// A turn body that is not the stored parts layout.
    #[error("bad-body")]
    BadBody,
    /// The vault refused, with its code.
    #[error("vault: {0}")]
    Vault(&'static str),
    /// The fold refused a written item, with its code: the batch is in the
    /// log.
    #[error("fold: {0}")]
    Fold(&'static str),
    /// A copy group whose batch's own turns and the two earliest of the
    /// log's of each capture path pass the cut (contract section 7).
    #[error("copy-group")]
    CopyGroup,
    /// A model's flag of a record that is not a turn of its own session
    /// (contract section 9.2): the `why_not` the flag tool returns.
    #[error("not-own-session")]
    NotOwnSession,
    /// A withdrawal or a restore of a record an erasure names (contract
    /// section 8.4).
    #[error("erased")]
    Erased,
    /// A withdrawal of a record already withdrawn.
    #[error("already-withdrawn")]
    AlreadyWithdrawn,
    /// A restore of a record not withdrawn.
    #[error("not-withdrawn")]
    NotWithdrawn,
}

impl CaptureError {
    /// The codes, in the order of the contract's table.
    pub const ALL: [&'static str; 10] = [
        "unknown-tool",
        "record",
        "bad-body",
        "vault",
        "fold",
        "copy-group",
        "not-own-session",
        "erased",
        "already-withdrawn",
        "not-withdrawn",
    ];

    /// The stable code.
    pub fn code(&self) -> &'static str {
        match self {
            CaptureError::UnknownTool => "unknown-tool",
            CaptureError::Record => "record",
            CaptureError::BadBody => "bad-body",
            CaptureError::Vault(_) => "vault",
            CaptureError::Fold(_) => "fold",
            CaptureError::CopyGroup => "copy-group",
            CaptureError::NotOwnSession => "not-own-session",
            CaptureError::Erased => "erased",
            CaptureError::AlreadyWithdrawn => "already-withdrawn",
            CaptureError::NotWithdrawn => "not-withdrawn",
        }
    }
}

impl From<VaultError> for CaptureError {
    fn from(e: VaultError) -> CaptureError {
        CaptureError::Vault(e.code())
    }
}

impl From<StateError> for CaptureError {
    fn from(e: StateError) -> CaptureError {
        CaptureError::Fold(e.code())
    }
}
