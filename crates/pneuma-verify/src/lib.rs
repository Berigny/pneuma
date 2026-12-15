//! The thin verifier of design 5 and 10 (foundation 3.3, `pneuma-verify`,
//! step F4.6). The contract is `docs/contracts/verify.md`.
//!
//! - [`verify_vault`] checks a vault as of a seq: CER's verifier over its
//!   log, every record against the profile and its log rules, every blob,
//!   every written grade event replayed by the fold as of the seq its
//!   stamp names, and every placed record's codes derived by the walk rule.
//! - [`verify_export`] checks an export the same way with no keys: CER's
//!   verifier over its manifest and segments, and the codes and rule-set
//!   records of its `pneuma.json` against those its lines give. The
//!   `pneuma-verify-export` binary runs it in a process of its own.
//! - [`verify_vault_anchored`] adds the anchor file the person keeps,
//!   checked against the vault's log (step F5.3): `anchor-mismatch`.
//! - A [`Report`] lists each [`Found`] finding, one of [`Finding::ALL`] or
//!   `anchor-mismatch`, with the seq, record and factor it names; the
//!   records erased; and the unsigned tail's count, never as a finding
//!   (question 24's default).
//! - [`verify_vault_without`], [`verify_vault_anchored_without`] and
//!   [`verify_export_without`] leave one check out: the removal seam.
//! - [`codes_as_of`] gives each placed record's codes by name, as an export
//!   carries them.
//!
//! The full verifier (F10.3) adds decay, demotion and rule replay as
//! findings, unknown rule sets and negative ages, puts `anchor-mismatch`
//! in [`Finding::ALL`], and checks the anchor file over an export.

// Every crate but the test-data crate denies float arithmetic
// (foundation 1.2 and 3.2).
#![deny(clippy::float_arithmetic)]

mod check;
mod finding;
mod logrules;
mod read;
mod recompute;
mod report;

pub use check::{
    verify_export, verify_export_without, verify_vault, verify_vault_anchored,
    verify_vault_anchored_without, verify_vault_without,
};
pub use finding::{Finding, Found, Report, VerifyError};
pub use recompute::{code_name, codes_as_of};
pub use report::REPORT_FORMAT;
