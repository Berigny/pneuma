//! Epic 52's prototypes, outside the shipped rules (README.md). Nothing
//! here is used by a shipped crate, writes a record or changes a stored
//! byte.
//!
//! - [`prompt_pairs`] (E52-T08): the person's own prompts, found by their
//!   words and returned with the replies that name them.
//! - [`derived`] (E52-T02): facts that name a subject, a predicate from a
//!   closed list and a value, and cite the exact bytes they rest on.

#![deny(clippy::float_arithmetic)]

pub mod derived;
pub mod prompt_pairs;
