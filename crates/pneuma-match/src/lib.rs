//! The byte checks design 9 keeps in plain code, part 1. The contract is
//! `docs/contracts/match.md`; the Python reference `tools/ref/match.py` is
//! the first implementation of its normalisations, citations and text view,
//! Unicode's `WordBreakTest.txt` the published data for its word
//! boundaries, and this crate the second implementation. Where they
//! disagree, the contract decides.
//!
//! - [`word_breaks`] and [`words`]: Unicode 17.0.0's default word
//!   boundaries (UAX #29, no dictionary), through `unicode-segmentation` at
//!   `=1.13.3`, and the segments among them that hold a letter or a digit,
//!   as byte offsets [`Word`] (section 1). [`UNICODE_VERSION`] is that
//!   version, asserted against the segmenter's own at compile time.
//! - [`normalise`], [`witness_normalise`] and [`witness_equal`]: the compare
//!   and witness normalisations of design 5, CRLF and lone CR to LF and
//!   runs of U+0020 to one, the witness then trimmed of U+0020 and LF at
//!   both ends; nothing else (section 2). Each is a list of [`NormStep`]s,
//!   [`Norm::without`] leaves one out, and [`Norm::check`] refuses an
//!   evidence set whose list of steps is not the crate's.
//! - [`citations`]: the record ids a reply cites as
//!   `record://sha256:<64 lowercase hex>`, once each, in order
//!   (section 3); [`citations_without`] leaves out one [`CitationRule`].
//! - [`text_view`]: the text of a record's parts that words and quotes
//!   read: a text part as captured, a JSON part as its string values in
//!   document order, keys, numbers and literals left out, or as its bytes
//!   when it does not parse; one piece per line (section 4).
//!   [`text_view_without`] leaves out one [`ViewRule`], and
//!   [`TEXT_VIEW_VERSION`] names the rule.
//!
//! Quotes (`quotes`, `ScopeCounter`, `QuoteRule`, `QuoteCheck`) are part 2,
//! step F7.1 (section 7). Nothing here decides whether a use counts: the
//! evidence set does, from the matches plain code writes (design 9).

// A pure crate (foundation 1.2): integers only, and none of the file
// system, network, process, thread, clock, environment, standard-stream or
// hash-ordered items that this crate's clippy.toml lists, nor std's Unicode
// predicates and case maps it adds; nothing written to standard error.
#![deny(
    clippy::float_arithmetic,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stderr
)]

mod cite;
mod error;
mod json;
mod norm;
mod view;
mod word;

pub use cite::{citations, citations_without, CitationRule, CITATION_PREFIX};
pub use error::{MatchError, StepProblem};
pub use norm::{normalise, witness_equal, witness_normalise, Norm, NormStep};
pub use view::{text_view, text_view_without, Form, ViewRule, TEXT_VIEW_VERSION};
pub use word::{word_breaks, words, Word};

/// The Unicode version of the word boundaries and of the letters and
/// digits that make a segment a word (section 1.1): `unicode-segmentation`
/// 1.13.3's tables. A change of either is a new version of the words every
/// quote counts.
pub const UNICODE_VERSION: (u8, u8, u8) = (17, 0, 0);

// The segmenter's own version must be this crate's, or the crate does not
// build: a new `unicode-segmentation` with other tables cannot slip in
// under the pin's name (section 6).
const _: () = {
    let (major, minor, update) = unicode_segmentation::UNICODE_VERSION;
    assert!(
        major == UNICODE_VERSION.0 as u64
            && minor == UNICODE_VERSION.1 as u64
            && update == UNICODE_VERSION.2 as u64,
        "unicode-segmentation's Unicode version is not pneuma-match's"
    );
};
