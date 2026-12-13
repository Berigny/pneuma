//! The query (contract, section 3): its members, the refusals checked
//! before any search, and the place, includes and cites filters, each a
//! plain-code reading of design 3's divisibility tests.

use pneuma_lattice::{modes_of, Category, Mode};

use crate::error::Refusal;

/// The most hits a query may ask for (design 7).
pub const LIMIT: u32 = 20;

/// The largest k of "cites at least k" a query may ask for: a walk holds at
/// most 16 citations (`docs/decisions.md`, 2026-12-06).
pub const CITES: u64 = 16;

/// A recall query, thin: the words, the place and includes filters, the
/// `cites?` parameter as a decimal string (foundation 12, question 18) and
/// the limit. `near`, `kinds`, `since`, `until`, `client`, `model`,
/// `session_id` and `inferred` arrive with F9.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query {
    /// The words searched for.
    pub text: String,
    /// "Under X": an address such as `b1`.
    pub place: Option<String>,
    /// "Includes mode M": a mode's address, `b1` to `b6`.
    pub includes: Option<String>,
    /// "Cites at least k": k as a decimal string.
    pub cites: Option<String>,
    /// How many hits at most, 1 to 20.
    pub limit: u32,
}

impl Query {
    /// A query for these words, with no filter and the limit of 20.
    pub fn new(text: &str) -> Query {
        Query {
            text: text.to_string(),
            place: None,
            includes: None,
            cites: None,
            limit: LIMIT,
        }
    }

    /// Every refusal that applies, in the order of [`Refusal::ALL`]; empty
    /// when the query may run (section 3.2). It reads `limit` and `cites`
    /// only: an unknown place is not refused but abstains through the
    /// recall set (reading 1).
    pub fn refusals(&self) -> Vec<Refusal> {
        let mut out = Vec::new();
        if self.limit == 0 {
            out.push(Refusal::LimitZero);
        }
        if self.limit > LIMIT {
            out.push(Refusal::LimitAbove20);
        }
        if let Some(Err(r)) = self.cites.as_deref().map(cites_of) {
            out.push(r);
        }
        out
    }

    /// The query's filters: unknown when its place or includes is (section
    /// 3.3).
    pub fn filter(&self) -> Filter {
        let place = self.place.as_deref().map(known_mode);
        let includes = self.includes.as_deref().map(known_mode);
        let unknown = matches!(place, Some(None)) || matches!(includes, Some(None));
        Filter {
            unknown,
            place: place.flatten(),
            includes: includes
                .flatten()
                .and_then(|c| Mode::from_block(c.top_block())),
            cites: self
                .cites
                .as_deref()
                .and_then(|k| cites_of(k).ok())
                .unwrap_or(0),
        }
    }
}

/// `cites` read: `bad-cites` unless a canonical decimal, `cites-above-16`
/// above 16, else k.
fn cites_of(text: &str) -> Result<u64, Refusal> {
    let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    if !digits || (text.len() > 1 && text.starts_with('0')) {
        return Err(Refusal::BadCites);
    }
    match text.parse::<u64>() {
        Ok(k) if k <= CITES => Ok(k),
        _ => Err(Refusal::CitesAbove16),
    }
}

/// The category an address names when it is a known place for a query: a
/// mode, since in the first slice every call passes no open pair, trio or
/// kind, and the core is never a place (decide contract, reading 42).
fn known_mode(address: &str) -> Option<Category> {
    Category::parse(address).filter(|c| c.depth() == 1 && (1..=6).contains(&c.top_block()))
}

/// A query's filters, read once (section 3.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Filter {
    /// The place or includes is unknown, so no record matches.
    pub unknown: bool,
    /// "Under X", when known.
    pub place: Option<Category>,
    /// "Includes mode M", when known.
    pub includes: Option<Mode>,
    /// "Cites at least k"; 0 when not asked.
    pub cites: u64,
}

impl Filter {
    /// Whether a record whose place in force is `place`, with these "also"
    /// entries and this many verified citations, passes every filter:
    /// "under X" when X is on its place's path, "includes M" when its place
    /// or an "also" entry lies in a block holding M, and "cites at least k"
    /// when it has k or more. A record with no place in force passes no
    /// place or includes filter.
    pub fn matches(&self, place: Option<&str>, also: &[String], citations: u64) -> bool {
        if self.unknown || citations < self.cites {
            return false;
        }
        let at = place.and_then(Category::parse);
        if let Some(x) = self.place {
            if !at.is_some_and(|p| p.lineage().any(|c| c == x)) {
                return false;
            }
        }
        if let Some(m) = self.includes {
            let mut all = at
                .into_iter()
                .chain(also.iter().filter_map(|a| Category::parse(a)));
            if !(at.is_some() && all.any(|c| modes_of(c.top_block()).contains(&m))) {
                return false;
            }
        }
        true
    }
}
