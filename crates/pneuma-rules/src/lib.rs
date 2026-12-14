//! The rule engines `pneuma-reason/0` and `pneuma-reason/1` of design
//! section 9, defined so that results never depend on rule or fact order. A
//! set runs under the engine it names: `pneuma-reason/1` adds requests for a
//! check and the status built-ins `unknown:<predicate>` and
//! `unresolved:<predicate>`, which read a claim's status from a completed
//! earlier stage (sections 1.4 and 4.4). The contract is
//! `docs/contracts/reason.md`; the Python reference `tools/ref/reason.py` is
//! the first implementation and this crate the second, and where they
//! disagree the contract decides.
//!
//! This part of the crate reads, checks, hashes and takes apart a rule set:
//!
//! - [`parse_toml`] loads a set from TOML 1.0 text, in two phases, or gives a
//!   [`LoadError`] with every [`LoadCode`] found (section 1).
//! - [`check`] gives every [`Finding`] of the fifteen lints in [`Lint::ALL`];
//!   [`check_without`] leaves one lint out (section 2).
//! - [`compile`] runs the checker and keeps what a run needs; its
//!   [`Compiled::facts`] checks each fact as it is added (section 4.1).
//! - [`hash`] is the SHA-256 of [`normalise`]'s canonical bytes (section 6).
//! - [`RuleSet::parts`] and [`RuleSet::without`] name the removable parts and
//!   take one away (section 7).
//! - [`Param`] is a parameter's three forms, and reads from any serde format
//!   with floats refused (section 1.3).
//!
//! And it runs a compiled set over facts:
//!
//! - [`Compiled::stage`] gives each predicate's stage (section 3).
//! - [`run`] runs the stages in order, each from scratch, and gives a [`Run`]
//!   with its [`Trace`], or a [`RunError`] for a limit passed or two
//!   conflicting fixed heads, and then no conclusion at all (section 4).
//! - [`Run::why`] and [`Run::why_not`] are views of the run's facts and
//!   trace, with no other code path (section 5).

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

mod check;
mod compile;
mod hash;
mod load;
mod param;
mod parts;
mod run;
mod set;
mod syntax;
mod text;
mod why;

pub use check::{check, check_without, Finding, Lint, Subject};
pub use compile::{compile, Compiled, FactError, Facts};
pub use hash::{hash, normalise, Json};
pub use load::{parse_toml, LoadCode, LoadError};
pub use param::Param;
pub use parts::{NotAPart, PartId};
pub use run::{run, Candidate, Fate, Run, RunError, Stage, Trace, Undecided};
pub use set::{
    Atom, Conflict, ConflictForm, Engine, Kind, Limit, Limits, Origin, Outranks, Overturn,
    Predicate, Rule, RuleKind, RuleSet, Status, ENGINE_ID,
};
pub use why::{Why, WhyNot};
