//! The five first-slice decisions of design 9's table as runs of the
//! shipped rule sets. The contract is `docs/contracts/decide.md`; the
//! Python reference `tools/ref/decide.py` is the first implementation and
//! this crate the second, and where they disagree the contract decides.
//!
//! A batch goes in as a JSON value; a builder reads it, refuses it whole
//! with every problem in reading order ([`Refused`], each code one of
//! [`BuildError::ALL`]), or gives the typed facts the set reads; the set
//! runs over them; and plain code reads the decision from the run's held
//! atoms and its candidates' fates alone, never beside the set.
//!
//! - [`shipped`]: the six sets under `rules/`, compiled in with
//!   `include_str!` beside their ids and hashes ([`SHIPPED`]), refused
//!   when a text gives another; [`load`] is the seam a test calls with a
//!   changed text. [`DecayParams`] holds the decay windows.
//! - [`PlaceFacts`] and [`place_in_force`] (section 3), [`EvidenceFacts`],
//!   [`taint_events`] and [`admit`] (section 4), [`StandingFacts`],
//!   [`thin_fact`] and [`standing`] (section 5), [`RecallFacts`],
//!   [`eligibility`] and [`abstain`] (section 6), [`LinkFacts`] and
//!   [`links`] (section 7). Each set's `*_run` and `*_decision` are the two
//!   halves, for a test that reads the run itself.
//! - [`Decision`]: the value with its [`RunStamp`](pneuma_profile::RunStamp),
//!   the rules that held and the overturn conditions that applied.
//! - [`rule_set_record`] and [`Shipped::records`]: each set written once
//!   as a `rules` record with its hash (design 9).
//!
//! Question 5's sixth reading lives in one place, [`thin_fact`] (grades
//! contract, section 4.4).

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

mod decision;
mod error;
mod evidence;
mod links;
mod place;
mod read;
mod recall;
mod shipped;
mod standing;

pub use decision::Decision;
pub use error::{BuildError, DecideError, Problem, Refused};
pub use evidence::{
    admit, day_secs, evidence_decision, evidence_run, taint_events, taint_sources, tool_kinds,
    Admission, Admissions, EvidenceFacts, Gains, How, Judged, Outcome, Taint, ToolUse, Witnessed,
    COPY_GROUP, COPY_PATHS, KINDS, MODEL_KINDS, PATHS,
};
pub use links::{
    links, links_decision, links_run, shared_depth, LinkChange, LinkFacts, LinkState, KIND_DEPTH,
};
pub use place::{
    place_decision, place_in_force, place_run, ClaimState, InForce, PlaceFacts, Places, Source,
    State, MODEL_CLAIMS,
};
pub use read::{FLAG, RECEIVED};
pub use recall::{
    abstain, eligibility, recall_decision, recall_run, skip_states, Abstain, AbstainReason,
    Eligibility, Recall, RecallFacts, RecallResult,
};
pub use shipped::{load, rule_set_record, shipped, DecayParams, Shipped, SHIPPED, TEXTS};
pub use standing::{
    standing, standing_decision, standing_run, thin_fact, Made, RecordStanding, StandingFacts,
    Standings, Stands, COUNTS, OWN_CARE,
};
