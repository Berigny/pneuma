//! The crate's errors, each with a stable kebab-case code (foundation
//! 4.7): the codes a builder refuses a batch with, the refusal that lists
//! every problem, and why a shipped set does not load or a decision cannot
//! be read.

use std::fmt;

use pneuma_rules::RunError;

/// A code a builder refuses a batch with (contract, section 2.3). The place
/// builder gives all eight; the others give the codes of their own
/// sections.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BuildError {
    /// A member unknown or missing, or a value not of its form.
    BadInput,
    /// An id a record or claim of the batch already has.
    RepeatedId,
    /// A seq another item of the batch already has.
    RepeatedSeq,
    /// A seq after the run's, or a time after the query's period.
    AfterRead,
    /// A record the batch does not hold.
    UnknownRecord,
    /// A retraction of a claim the batch does not hold.
    UnknownClaim,
    /// A retraction at a seq before its claim's.
    RetractionBeforeClaim,
    /// An "also" entry repeated, or the address beside it.
    BadAlso,
}

impl BuildError {
    /// The eight, in the order of the contract's Code table.
    pub const ALL: [BuildError; 8] = [
        BuildError::BadInput,
        BuildError::RepeatedId,
        BuildError::RepeatedSeq,
        BuildError::AfterRead,
        BuildError::UnknownRecord,
        BuildError::UnknownClaim,
        BuildError::RetractionBeforeClaim,
        BuildError::BadAlso,
    ];

    /// The stable code.
    pub fn code(self) -> &'static str {
        match self {
            BuildError::BadInput => "bad-input",
            BuildError::RepeatedId => "repeated-id",
            BuildError::RepeatedSeq => "repeated-seq",
            BuildError::AfterRead => "after-read",
            BuildError::UnknownRecord => "unknown-record",
            BuildError::UnknownClaim => "unknown-claim",
            BuildError::RetractionBeforeClaim => "retraction-before-claim",
            BuildError::BadAlso => "bad-also",
        }
    }
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// One problem of a batch: its code and a JSON pointer (RFC 6901) into the
/// batch, `""` for the batch itself.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Problem {
    /// The code.
    pub code: BuildError,
    /// Where.
    pub at: String,
}

/// A batch a builder refuses, whole: every problem it found, in reading
/// order (contract, section 2.3), never only the first. A refused batch
/// gives no facts and no run.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Refused {
    /// The problems, never empty.
    pub problems: Vec<Problem>,
}

impl Refused {
    /// Each problem's code, in order.
    pub fn codes(&self) -> Vec<BuildError> {
        self.problems.iter().map(|p| p.code).collect()
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, p) in self.problems.iter().enumerate() {
            let at = if p.at.is_empty() { "/" } else { &p.at };
            write!(f, "{}{} at {at}", if i == 0 { "" } else { "; " }, p.code)?;
        }
        Ok(())
    }
}

impl std::error::Error for Refused {}

/// Why the shipped sets do not load, or a run gives no decision.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DecideError {
    /// A set's text does not load: the engine's load codes.
    #[error("not-loaded: {set}: {codes:?}")]
    NotLoaded {
        /// The set's name, as `rules/` names its file.
        set: &'static str,
        /// The load codes, in the engine's order.
        codes: Vec<&'static str>,
    },
    /// A set loads but the checker refuses it.
    #[error("not-checked: {set}: {findings:?}")]
    NotChecked {
        /// The set's name.
        set: &'static str,
        /// Each finding, as the checker writes it.
        findings: Vec<String>,
    },
    /// A set's id is not the one compiled in.
    #[error("other-id: {set} is {got}")]
    OtherId {
        /// The set's name.
        set: &'static str,
        /// The id its text gives.
        got: String,
    },
    /// A set's hash is not the one compiled in: its text changed.
    #[error("other-hash: {set} is {got}")]
    OtherHash {
        /// The set's name.
        set: &'static str,
        /// The hash its text gives.
        got: String,
    },
    /// A parameter plain code reads is missing or out of its form.
    #[error("bad-param: {set}: {param}")]
    BadParam {
        /// The set's id.
        set: String,
        /// The parameter, or the enum, plain code reads.
        param: &'static str,
    },
    /// A fact a builder wrote is one the set refuses: the builder and the
    /// set disagree.
    #[error("bad-fact: {set}: {code}")]
    BadFact {
        /// The set's id.
        set: String,
        /// The engine's code.
        code: &'static str,
    },
    /// A tool use of a kind that is not one of the evidence set's tool
    /// kinds.
    #[error("unknown-tool: {kind}")]
    UnknownTool {
        /// The kind.
        kind: String,
    },
    /// The run concluded nothing (`pneuma-rules`, section 4.5).
    #[error("run: {0}")]
    Run(RunError),
    /// The run holds what the decision cannot read, as no shipped set
    /// gives: a second place for a record, an undecided claim.
    #[error("not-read: {set}: {what}")]
    NotRead {
        /// The set's id.
        set: String,
        /// What was found.
        what: String,
    },
}

impl DecideError {
    /// The codes, in the order of the variants.
    pub const CODES: [&'static str; 9] = [
        "not-loaded",
        "not-checked",
        "other-id",
        "other-hash",
        "bad-param",
        "bad-fact",
        "unknown-tool",
        "run",
        "not-read",
    ];

    /// The stable code.
    pub fn code(&self) -> &'static str {
        match self {
            DecideError::NotLoaded { .. } => "not-loaded",
            DecideError::NotChecked { .. } => "not-checked",
            DecideError::OtherId { .. } => "other-id",
            DecideError::OtherHash { .. } => "other-hash",
            DecideError::BadParam { .. } => "bad-param",
            DecideError::BadFact { .. } => "bad-fact",
            DecideError::UnknownTool { .. } => "unknown-tool",
            DecideError::Run(_) => "run",
            DecideError::NotRead { .. } => "not-read",
        }
    }
}
