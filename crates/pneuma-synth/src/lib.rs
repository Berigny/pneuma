//! Tests only (foundation 3.3, `pneuma-synth`, step F4.7): the scenario
//! format `pneuma-scenario/0`, seeded pseudo-words, and a runner that
//! plays a scenario through the crates under test on `MemLog` and
//! `SqliteLog`. The contract is `docs/contracts/synth.md`; the Python
//! reference `tools/ref/synth.py` is the first implementation and writes
//! every expectation a scenario holds, never this crate.
//!
//! - [`words`] is the pseudo-word generator, xorshift64* over a fixed
//!   table of syllables (section 2).
//! - [`scenario`] is the format: a text's bytes, decimal strings, and the
//!   check of a scenario's form (sections 2 and 3).
//! - [`Runner`] plays a scenario's steps over a vault on a [`Watched`] log
//!   and gives each step's outcome (section 4); [`VaultTexts`] is recall's
//!   text source over the vault's blobs.
//! - [`generate`] is the generated vault's plan, `pneuma-generated/0`, from
//!   one seed and a count of records, and [`shape`] its statistics, read
//!   from a plan or from the vault built from it (section 7).
//! - [`flush`] is the flush cost: a generated vault's capture batches
//!   through a durability seam that counts each sync and flushes and times
//!   it, or stubs it out (section 9, E20-T01).
//! - [`timing`] is foundation 5.11's measures but the quote check, each a
//!   release binary `pneuma-time-<measure>`, and the `scale` job's driver,
//!   `pneuma-time-scale`, which writes `timings.json` (section 10).
//!
//! Nothing depends on this crate, not even as a dev-dependency (foundation
//! 3.2). The spine of foundation 6.1 is `tests/spine.rs`.

mod error;
pub mod flush;
pub mod generate;
mod runner;
pub mod scenario;
pub mod shape;
mod texts;
pub mod timing;
mod watched;
pub mod words;

pub use error::{RunError, ScenarioError};
pub use runner::{
    advance, hook_event, micros, paste_event, report_outcome, Delivered, NoSync, Runner, Trace,
    KEK, VAULT,
};
pub use scenario::{Scenario, FORMAT};
pub use texts::VaultTexts;
pub use watched::{Watch, Watched};
pub use words::{words, Words};
