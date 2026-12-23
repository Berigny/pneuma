//! A fingerprint of term ids (E57-T02): 64 bits counted in whole numbers
//! from the keyed term ids of a record, as a small fallback for the
//! similarity half when no similarity model is there. A spike: no crate
//! depends on it, and it writes no file and no record.
//!
//! - [`Fingerprint`]: for each of 64 positions, add 1 for each distinct
//!   term id whose bit there is set and subtract 1 otherwise; the
//!   fingerprint's bit is set where the sum is above 0. Two fingerprints
//!   differ by the number of bits that differ
//!   ([`Fingerprint::differing_bits`]).
//! - [`Fingerprints`]: fingerprints by record id, held in memory, with a
//!   brute-force search ordered by differing bits and then by record id,
//!   and [`Fingerprints::erase`].
//! - [`figures`]: the comparison with the similarity crate's test model on
//!   the assistant eval's records, and on a seeded set of the spike's own.
//!
//! A fingerprint holds no word: it is made from term ids, which are keyed
//! (`docs/contracts/recall.md`, section 1.3), and is derived, so it can be
//! made again from the log. It proposes and never decides: similarity is
//! never evidence (design 9). The README states what any later use would
//! have to keep.

// Whole numbers only (foundation 1.2), as the pure crates count.
#![deny(clippy::float_arithmetic)]

pub mod figures;
mod fingerprint;

pub use fingerprint::{head, term_ids, Fingerprint, Fingerprints, POSITIONS};
