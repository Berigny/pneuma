//! The crate's one error type, with stable kebab-case codes (foundation
//! 4.7; contract, "Conformance").

/// Why a grade, a recall state or fade ticks were refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
pub enum GradeError {
    /// An age below 0, in [`recall_state`](crate::recall_state) or
    /// [`ticks`](crate::ticks): never clamped to 0 (foundation 2.4).
    #[error("negative-age")]
    NegativeAge,
    /// A history that is empty, does not start at age 0, or does not
    /// strictly ascend.
    #[error("bad-history")]
    BadHistory,
    /// A counted grade of Disputed, which the count never gives: as a
    /// record's, or as the target of [`needs`](crate::needs).
    #[error("not-counted")]
    NotCounted,
    /// Both of the standing set's conclusions at once, which its conflict
    /// rules out.
    #[error("demoted-and-disputed")]
    DemotedAndDisputed,
    /// `disputed` for a record whose grade after the cap is not Thin, which
    /// the standing set never concludes.
    #[error("disputed-not-thin")]
    DisputedNotThin,
}

impl GradeError {
    /// The five, in the order of the contract's table.
    pub const ALL: [GradeError; 5] = [
        GradeError::NegativeAge,
        GradeError::BadHistory,
        GradeError::NotCounted,
        GradeError::DemotedAndDisputed,
        GradeError::DisputedNotThin,
    ];

    /// The stable code.
    pub fn code(self) -> &'static str {
        match self {
            GradeError::NegativeAge => "negative-age",
            GradeError::BadHistory => "bad-history",
            GradeError::NotCounted => "not-counted",
            GradeError::DemotedAndDisputed => "demoted-and-disputed",
            GradeError::DisputedNotThin => "disputed-not-thin",
        }
    }
}
