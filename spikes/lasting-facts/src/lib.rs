//! Epic 52's prototypes, outside the shipped rules (README.md). Nothing
//! here is used by a shipped crate, writes a record or changes a stored
//! byte.
//!
//! - [`prompt_pairs`] (E52-T08): the person's own prompts, found by their
//!   words and returned with the replies that name them.
//! - [`derived`] (E52-T02): facts that name a subject, a predicate from a
//!   closed list and a value, and cite the exact bytes they rest on.
//! - [`valid_time`] (E52-T03): what held on a day, as known at a log
//!   position.
//! - [`lasting`] (E52-T04): which facts take no fade ticks.
//! - [`brief`] (E52-T05): a working set filled to a budget.
//! - [`bridge`] (E52-T06): similarity proposing derived facts when exact
//!   recall finds nothing.
//! - [`place_question`] (E59-T05) adds checked sources to ordinary recall
//!   for questions with known subjects and predicate wordings.

#![deny(clippy::float_arithmetic)]

pub mod axes;
pub mod bridge;
pub mod brief;
pub mod derived;
pub mod lasting;
pub mod place_question;
pub mod prompt_pairs;
pub mod regions;
pub mod valid_time;
pub mod walk_axis;
