//! Record codes. See `docs/spikes/codes-and-walks.md`, sections 2 and 5,
//! and design section 3.
//!
//! A record's code is the product of the primes its walk visits, one code
//! per dictionary on its place's path. Codes are coordinate/0 values:
//! canonical decimal strings below 2^1024, never JSON numbers or fixed-width
//! integers, in every layer.
//!
//! - [`Code`] holds a canonical decimal string; it serialises as a JSON
//!   string and reads only from one.
//! - [`encode`], [`decode`] and [`divides`] are coordinate/0's operations,
//!   run by `pneuma-coordinate`, copied from CER unchanged.
//! - [`Record`] derives a record's walks and its named codes.
//! - [`Query`] is design section 3's four queries, as divisibility tests on
//!   decimal strings.
//! - [`FactorIndex`] answers divisibility from rows of primes and exponents,
//!   as coordinate/0's "Indexing" advises.
//! - [`Tagged`] is coordinate/0's tagged form, for exports and query results.
//!
//! A code is derived, never stored in a record or part of its id.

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

mod code;
mod index;
mod query;
mod record;
mod tagged;

pub use code::{decode, divides, encode, Code};
pub use index::{FactorIndex, FactorRow, ObjectRow};
pub use pneuma_coordinate::{Error, Factor};
pub use query::{Query, QueryTest};
pub use record::{codes_of_walk, NamedCode, Record, PLACE};
pub use tagged::{CodeSet, Tagged, TaggedError};
