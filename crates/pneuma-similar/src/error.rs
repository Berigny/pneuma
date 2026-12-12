//! What can go wrong outside the model (contract section 5.5). An error
//! names its kind only, never a record id, a path or a text.

use core::fmt;
use std::io::ErrorKind;

/// Why building, swapping, opening or erasing failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimilarError {
    /// The file system refused a step; the kind is the operating system's.
    Io(ErrorKind),
    /// A record id is empty or holds a byte outside `!` to `~`.
    BadId,
    /// Two items of one build name the same record id.
    RepeatedId,
    /// An index file is not in the form of section 5.2, or its model's
    /// hash is not its folder's.
    BadIndex,
    /// The `current` pointer is not in the form of section 5.1.
    BadPointer,
    /// A model folder already holds generation 4,294,967,295.
    NoGenerationLeft,
}

impl SimilarError {
    /// The error's code, kebab-case.
    pub fn code(&self) -> &'static str {
        match self {
            SimilarError::Io(_) => "io",
            SimilarError::BadId => "bad-id",
            SimilarError::RepeatedId => "repeated-id",
            SimilarError::BadIndex => "bad-index",
            SimilarError::BadPointer => "bad-pointer",
            SimilarError::NoGenerationLeft => "no-generation-left",
        }
    }
}

impl fmt::Display for SimilarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SimilarError::Io(kind) => write!(f, "io: {kind}"),
            other => f.write_str(other.code()),
        }
    }
}

impl std::error::Error for SimilarError {}
