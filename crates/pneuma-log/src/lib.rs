// From CER's evidence-log at commit 015d60cd, changed since (NOTICE).
//! store/0 formats: the pure part of a verifiable append-only evidence store.
//! See `spec/store-0.md`.
//!
//! Everything here is a function of its inputs. There is no file system,
//! network, clock, process, thread or randomness, so the same code runs in a
//! native store, in WebAssembly and in the language bindings, and gives the
//! same bytes everywhere.
//!
//! - [`entry`]: the log entry, `log-entry/0`, and the entry hash
//! - [`line`](mod@line): segment lines that pair an entry with its object or attestation
//! - [`merkle`]: the RFC 9162 tree hash, inclusion and consistency proofs
//! - [`genesis`]: the store/0 genesis object, whose id is the log id
//! - [`checkpoint`]: the checkpoint/0 object
//! - [`lane`]: subject keys, lanes and the heads fold
//! - [`clock`]: received time, service time and millisecond formatting
//! - [`manifest`]: the export manifest, segments/0
//! - [`report`]: finding codes (`S_` codes), findings and `store-report/0`
//! - [`verify`]: the streaming verifier, for a live store's lines and for exports
//! - [`schemas`]: refs and hashes of the store's own schemas

#![deny(clippy::float_arithmetic)]

pub mod checkpoint;
pub mod clock;
pub mod entry;
pub mod genesis;
pub mod lane;
pub mod line;
pub mod manifest;
pub mod merkle;
pub mod report;
pub mod schemas;
pub mod verify;

/// The spec version this crate implements, and `v` of the genesis content.
pub const STORE_SPEC: &str = "store/0";

pub use checkpoint::Checkpoint;
pub use entry::{Entry, Kind, ENTRY_V};
pub use genesis::{Genesis, STORE_SYSTEM};
pub use lane::{lane_of, subject_of, Heads, SubjectKey, RECORD};
pub use line::{attestation_ref, parse_line, render_line, Body, Line};
pub use manifest::{Manifest, SegmentRef};
pub use merkle::Digest;
pub use report::{Finding, FindingCode, Source, StoreReport};
pub use verify::{verify_export, Verifier, VerifyOptions};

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
