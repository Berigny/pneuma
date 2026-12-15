//! What the capturer refuses, each with a stable kebab-case code
//! (foundation 4.7; contract section 7). Messages carry codes and names,
//! never captured bytes.

use pneuma_state::StateError;
use pneuma_vault::VaultError;

/// A refusal of the capturer or of `build_batch`.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CaptureError {
    /// An event a later step of full capture takes: a paste, a capture
    /// card or an act (F8.1b), or a tool of a taint source (F8.1c).
    /// Nothing is kept.
    #[error("later-step: {0}")]
    LaterStep(&'static str),
    /// A tool kind the evidence set does not list.
    #[error("unknown-tool")]
    UnknownTool,
    /// A record the profile refuses, a stored part longer than a
    /// four-byte length holds, a batch whose refs do not hold, a person's
    /// id that is not one, or an edit with no person set.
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
}

impl CaptureError {
    /// The codes, in the order of the contract's table.
    pub const ALL: [&'static str; 7] = [
        "later-step",
        "unknown-tool",
        "record",
        "bad-body",
        "vault",
        "fold",
        "copy-group",
    ];

    /// The stable code.
    pub fn code(&self) -> &'static str {
        match self {
            CaptureError::LaterStep(_) => "later-step",
            CaptureError::UnknownTool => "unknown-tool",
            CaptureError::Record => "record",
            CaptureError::BadBody => "bad-body",
            CaptureError::Vault(_) => "vault",
            CaptureError::Fold(_) => "fold",
            CaptureError::CopyGroup => "copy-group",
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
