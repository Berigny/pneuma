//! Why an evidence set's list of normalisation steps is refused
//! (contract section 2.4).

/// Why a step name in an evidence set's `compare_norm` or `witness_norm`
/// is refused, or a step the normalisation applies is missing from it
/// (section 2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum MatchError {
    /// The list names a step this crate does not have.
    #[error("unknown-step")]
    UnknownStep,
    /// The list names a step of this crate that the normalisation does not
    /// apply.
    #[error("step-not-applied")]
    StepNotApplied,
    /// The normalisation applies a step the list does not name.
    #[error("step-not-named")]
    StepNotNamed,
}

impl MatchError {
    /// The three, in the order of the contract's table.
    pub const ALL: [MatchError; 3] = [
        MatchError::UnknownStep,
        MatchError::StepNotApplied,
        MatchError::StepNotNamed,
    ];

    /// The stable code.
    pub fn code(self) -> &'static str {
        match self {
            MatchError::UnknownStep => "unknown-step",
            MatchError::StepNotApplied => "step-not-applied",
            MatchError::StepNotNamed => "step-not-named",
        }
    }
}

/// One problem with a list of steps: why, and the step's name as the list
/// gives it or, for a step not named, as the crate names it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StepProblem {
    pub error: MatchError,
    pub step: String,
}
