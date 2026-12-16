// From CER's evidence-core at commit 015d60cd, changed since (NOTICE).
//! evidence/0 core.
//!
//! A small, portable evidence object that sits beside an existing system of
//! record: it proves what a record said, under which schema version, who wrote
//! it, when, and what it replaced. See `spec/evidence-0.md`.
//!
//! - [`json`]: strict JSON parsing (duplicate keys, unsafe numbers and lone
//!   surrogates are errors)
//! - [`canon`]: RFC 8785 canonical JSON and SHA-256 digests
//! - [`object`]: shape rules, ids, and integrity checks
//! - [`attest`]: Ed25519 attestations kept outside the object
//! - [`verify`]: the full verification pipeline and its report
//! - [`api`]: byte-level entry points shared by the CLI and the language bindings

#![deny(clippy::float_arithmetic)]

pub mod api;
pub mod attest;
pub mod canon;
pub mod error;
pub mod json;
pub mod object;
pub mod time;
pub mod verify;

pub use error::{Code, Error, Result};
pub use json::Value;

/// The unit tests' time bound (Epic 43, E43-T01), as tests/bound/mod.rs
/// sets for each integration test: it starts first, by its name, and ends
/// the run with a failure if a mutant has made a test hang.
#[cfg(test)]
#[allow(
    clippy::disallowed_methods,
    reason = "a test bound: the library itself has no thread, clock or process"
)]
#[test]
fn a_bound_stops_a_run_that_hangs() {
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(120));
        eprintln!("the unit tests ran past their bound of 120 seconds");
        std::process::exit(1);
    });
}
