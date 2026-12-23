//! The grade of design section 5 in plain code. The contract is
//! `docs/contracts/grades.md`; the Python reference `tools/ref/grades.py` is
//! the first implementation and this crate the second, and where they
//! disagree the contract decides.
//!
//! Facts already decided go in: the four counts of a record's items, whether
//! the record is capped as model-written, and what the standing set
//! (`rules/standing.toml`) concludes for it. Levels, grades, tiers and
//! recall states come out. Nothing here decides which items count or
//! whether a supersession or contradiction stands; the rule engine's sets
//! do (design 9).
//!
//! - [`Level::from_count`], [`levels`] and [`constraint_and_adaptation`]: the bands
//!   that turn [`Counts`] into [`Levels`] (section 1). [`Item`] names each
//!   kind of item and the [`Factor`] it counts toward, and
//!   [`intact_count`] gives the intact count from its checks (reading 8).
//! - [`product`]: the exact product as `"n/d"`; [`display::values`] and
//!   [`display::score`], shown only (section 2).
//! - [`counted_grade`] and [`tier`] (section 3).
//! - [`final_grade`]: the counted grade, then the model-written cap, then
//!   the standing set's [`Standing::demoted`] or [`Standing::disputed`],
//!   giving [`Graded`]; [`final_grade_without`] leaves out one
//!   [`FinalStep`] (section 4).
//! - [`recall_state`] for a grade, an age and its fade ticks, under
//!   [`Windows`]; [`recall_state_without`] leaves out one [`WindowRule`]
//!   (section 5).
//! - [`History`], a record's grade as each period starts, and [`ticks`],
//!   its fade ticks as of a period; [`ticks_without`] leaves out one
//!   [`WindowRule`] (section 6).
//! - [`needs`]: the fewest more items a record's counts lack for a named
//!   grade, as [`Needs`], each part a [`Need`]; it explains only, and
//!   nothing above reads it (section 11).
//!
//! Periods and ages are arguments: nothing here reads a clock (foundation
//! 2.4). Exact values are fractions of integers (foundation 1.2).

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

pub mod display;
mod error;
mod grade;
mod history;
mod level;
mod needs;
mod standing;
mod value;
mod window;

pub use error::GradeError;
pub use grade::{counted_grade, tier, Grade};
pub use history::{ticks, ticks_without, History};
pub use level::{
    constraint_and_adaptation, intact_count, levels, Counts, Factor, IntactChecks, Item, Level,
    Levels,
};
pub use needs::{needs, Need, Needs};
pub use standing::{final_grade, final_grade_without, FinalStep, Graded, Standing};
pub use value::{product, Product};
pub use window::{recall_state, recall_state_without, RecallState, WindowRule, Windows};
