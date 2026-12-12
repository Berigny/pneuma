//! The adapter (contract section 6): the one part of this pure crate that
//! touches the outside. `disk` reads and writes the index folders and the
//! `current` pointer; `score` turns a float score into hundredths. Each
//! file allows only the lints it needs, with its reason.

mod disk;
mod score;

pub use disk::{Built, INDEX_FILE, POINTER};
pub use score::hundredths_of_score;
