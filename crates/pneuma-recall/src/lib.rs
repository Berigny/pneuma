//! The exact half of recall, thin (foundation 3.3, `pneuma-recall`, step
//! F4.5). The contract is `docs/contracts/recall.md`; the Python reference
//! `tools/ref/recall.py` is the first implementation and this crate the
//! second.
//!
//! - [`terms`] is term normaliser v1, [`record_terms`] the same over a
//!   record's text view, and [`TermId`] a term's keyed id in its own
//!   keyspace, never a prime (section 1).
//! - [`ExactIndex`] holds each record's term ids under its read scope
//!   ([`Scope`]), rebuilt from the log one item at a time with the record's
//!   parts from a [`TextSource`] (section 2).
//! - [`Query`] holds the words, the place and includes filters, `cites?`
//!   and the limit; [`Query::refusals`] gives the refusals checked before
//!   any search, and [`Filter`] the filters (section 3).
//! - [`answer`] orders the records a query reached, checks each hit in
//!   order up to the limit, and reads the hits and the abstain reason from
//!   a run of the recall set (sections 4 and 5).
//! - [`recall`] is one call: the caller's scope, the lookup, each record
//!   read from the state, the answer, and the [`UseFact`] (sections 6 and
//!   7). [`Verifier`] is the vault's check of a hit.
//!
//! The order's other positions, budgets, siblings,
//! the similarity half, `get`, the brief and the views arrive with F9.

// Every crate but the test-data crate denies float arithmetic
// (foundation 1.2 and 3.2).
#![deny(clippy::float_arithmetic)]

mod answer;
mod error;
mod index;
mod query;
mod recall;
mod terms;

pub use answer::{answer, Answer, Candidate, Hit, Search, Why, SKIPS};
pub use error::{RecallError, Refusal};
pub use index::{
    Doc, ExactIndex, MemTexts, OpenedIndex, ReadIndex, Scope, TextSource, INDEXED, INDEX_FORMAT,
    SAVED_FORMAT,
};
pub use query::{Filter, Query, CITES, LIMIT};
pub use recall::{recall, use_fact, Answered, Caller, Reply, UseFact, Verifier, CLIENTS};
pub use terms::{record_terms, terms, TermId, NORMALISER, TERM_ID_LEN, TERM_LABEL};
