//! The log folded as of a seq. The contract is `docs/contracts/state.md`;
//! the Python reference `tools/ref/state.py` is the first implementation
//! and this crate the second, and where they disagree the contract
//! decides.
//!
//! - [`State::new`] is an empty fold under the shipped sets, and
//!   [`State::without`] one that never counts an item (section 10).
//!   [`State::apply`] folds the next log item in seq order, or refuses it
//!   with a [`Refusal`] and leaves the fold as it was (section 3);
//!   [`State::as_of`] folds a [`FactLog`](pneuma_profile::FactLog)'s items
//!   up to a seq.
//! - [`State::record`] is a graded record's [`RecordView`] as of the head
//!   (section 5): its [`Counted`] items and counts, levels, grades,
//!   standing, history, fade ticks, recall state, place and links.
//!   [`State::made`] lists each supersession's and contradiction's state
//!   (section 6).
//! - [`State::due_events`] lists the grade and link events due as of the
//!   head, each a record read at the head (section 7).
//! - [`replay`] reads one written event again as of the seq its stamp
//!   names, and [`verify_written`] every event the fold writes in a log,
//!   each against the event the fold lists in its place (section 12).
//!   [`State::arranged`] folds with every batch the decide builders read in
//!   another [`Order`], which changes nothing (section 12.3).
//!
//! The fold builds the batches the decide builders read and runs the
//! shipped sets through `pneuma-decide`; it writes no fact of its own
//! beside them. The standing run's `thin(t)` is the standing builder's,
//! read under question 5's sixth reading, reading 6, as the owner chose
//! it (grades contract, section 4.4).

// A pure crate (foundation 1.2): integers only, and none of the file
// system, network, process, thread, clock, environment, standard-stream or
// hash-ordered items that this crate's clippy.toml lists; nothing written to
// standard error.
#![deny(
    clippy::float_arithmetic,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stderr
)]

mod counted;
mod due;
mod error;
mod fold;
mod json;
mod layers;
mod log;
mod order;
mod replay;
mod state;

#[cfg(test)]
extern crate self as pneuma_state;

pub use counted::Counted;
pub use error::{Refusal, StateError};
pub use fold::MadeState;
pub use order::Order;
pub use replay::{
    fold_and_verify_written, replay, verify_written, verify_written_without, Mismatch, Replayed,
    WrittenFinding, NOTHING_DUE,
};
pub use state::{PlaceView, RecordView, State};
