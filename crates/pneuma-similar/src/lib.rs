//! The similarity half's seam (design 7, "The similarity half"): the model
//! trait, the integer test model, whole hundredths, brute-force search with
//! ties broken by record id, and an index built beside the old one and
//! swapped in. The contract is `docs/contracts/similar.md`; the Python
//! reference `tools/ref/similar.py` is the first implementation of the test
//! model, its hundredths, the search order and the index file, and this
//! crate the second. Where they disagree, the contract decides.
//!
//! - [`SimilarityModel`]: a model's [`ModelVersion`] and the [`Entry`] it
//!   gives a text, or a [`ModelError`] when it cannot run (section 1).
//! - [`TestModel`]: integer counts in 64 buckets, each word of the compare
//!   normalisation going to the bucket that SHA-256 of a fixed label and the
//!   word gives, modulo 64 (section 1).
//! - [`Hundredths`] and [`hundredths`]: the exact score, 0 to 100, the
//!   only form other crates see (section 2).
//! - [`SimilarIndex`]: entries by record id; [`SimilarIndex::search`]
//!   compares the query with every entry and orders by hundredths, then
//!   by record id (section 3); [`SimilarIndex::query`] gives an empty list
//!   and a [`Notice`] when the model fails (section 4).
//! - The adapter: building beside, swapping the `current` pointer with one
//!   rename, opening, and erasing a record from every index folder
//!   (section 5); and a float score rounded down to hundredths
//!   ([`hundredths_of_score`], section 6). It is the one part of this pure
//!   crate that touches files or floats.
//!
//! Similarity is never evidence (design 9): nothing here decides, counts or
//! places, and no crate that does can reach this one (`pneuma-scan deps`).

// A pure crate (foundation 1.2) outside its adapter: integers only, and none
// of the file system, network, process, thread, clock, environment,
// standard-stream or hash-ordered items that this crate's clippy.toml lists;
// nothing written to standard error. The adapter's files allow what they
// need, each with its reason (section 6).
#![deny(
    clippy::float_arithmetic,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stderr
)]

mod adapter;
mod error;
mod folder;
mod hundredths;
mod index;
mod model;

pub use adapter::{hundredths_of_score, Built, INDEX_FILE, POINTER};
pub use error::SimilarError;
pub use folder::{next_generation, Folder};
pub use hundredths::{hundredths, Hundredths};
pub use index::{drop_lines, valid_id, Inferred, Notice, SimilarIndex, INDEX_HEADER, LIMIT};
pub use model::{
    bucket, words, Entry, ModelError, ModelVersion, SimilarityModel, TestModel, BUCKETS, LABEL,
    MAX_WORDS,
};
