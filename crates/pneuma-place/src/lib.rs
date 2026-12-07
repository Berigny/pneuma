//! Design 3's placement in plain code. The contract is
//! `docs/contracts/place.md`; the Python reference `tools/ref/place.py` is
//! the first implementation and this crate the second, and where they
//! disagree the contract decides.
//!
//! A record's declared parts, an open set and the type list go in; its
//! default place, the modes it evidences and the unmet pair and uncovered
//! counts come out, and for a candidate category the overlap bands that
//! hold. Nothing here decides which place is in force for a record, what a
//! band suggests, or opens a category: the rule sets and the person do
//! (design 8 and 9).
//!
//! - [`Part`], a declared part of a [`PartKind`], and [`MediaType`], the
//!   type an attachment declares (section 1).
//! - [`TypeList`]: which parts give each mode, from the place set's
//!   parameters, refused with every [`BadEntry`] (section 1.3).
//! - [`default_place`]: the lowest open block holding every mode the parts
//!   give, else the first mode with the rest as "also" entries, as a
//!   [`DefaultPlace`]; [`default_place_without`] leaves out one
//!   [`TypeRule`] (section 2).
//! - [`evidences`]: whether a place evidences a mode (section 3).
//! - [`is_unmet`], [`is_uncovered`], [`unmet_pairs`] and [`uncovered`] over
//!   places in force; each has a `_without` that leaves out one
//!   [`CountRule`] (section 4).
//! - [`bands`]: design 8's overlap bands that hold for a candidate category,
//!   from its count and a [`Cover`] for its parent and each sibling, as
//!   [`Band`]s; counts no sets can have are a [`BandError`];
//!   [`bands_without`] leaves out one [`BandRule`] (section 5).
//!
//! Every shipped call passes [`Open::none()`]: nothing opens a pair, trio or
//! kind before phase 2 (section 7). Tests build other open sets.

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

mod bands;
mod counts;
mod media;
mod place;
mod types;

pub use bands::{bands, bands_without, Band, BandError, BandRule, Cover};
pub use counts::{
    evidences, is_uncovered, is_uncovered_without, is_unmet, is_unmet_without, uncovered,
    uncovered_without, unmet_pairs, unmet_pairs_without, CountRule,
};
pub use media::{MediaType, Part, PartKind};
pub use place::{
    default_place, default_place_without, modes_given, DefaultPlace, TypeRule, FALLBACK,
};
pub use types::{BadEntry, PlaceError, TypeList};

pub use pneuma_lattice::{Category, Mode, Place};
pub use pneuma_walks::Open;
