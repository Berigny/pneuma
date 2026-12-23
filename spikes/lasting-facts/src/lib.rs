//! Epic 52's prototypes, outside the shipped rules (README.md). Nothing
//! here is used by a shipped crate, writes a record or changes a stored
//! byte.
//!
//! - [`prompt_pairs`] (E52-T08): the person's own prompts, found by their
//!   words and returned with the replies that name them.

#![deny(clippy::float_arithmetic)]

pub mod prompt_pairs;
