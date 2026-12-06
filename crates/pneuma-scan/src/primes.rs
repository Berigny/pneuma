//! The word-to-prime check (`docs/contracts/scan.md`, section 11): no
//! data file outside the lattice's own maps words to lattice primes
//! (design 3, "Words are never primes"; design 8, "Rule for builders").

use std::collections::{BTreeMap, BTreeSet};

use crate::data::{self, Node, Value};
use crate::lexicon::line_of;
use crate::{finding, Finding};

/// How many primes the lattice holds: 27 blocks of ten (design 3).
pub const LATTICE_PRIMES: usize = 270;

/// The fewest distinct words a table pairs with lattice primes.
pub const TABLE_WORDS: usize = 3;

/// Where the lattice keeps its own data, which names its blocks, positions
/// and steps beside their primes, and why each may.
pub const PRIMES_EXEMPT: [(&str, &str); 2] = [
    (
        "crates/pneuma-lattice/",
        "the lattice itself (foundation 3.3)",
    ),
    (
        "spikes/vectors/lattice.json",
        "the lattice's vectors, which the spike's generator writes and only tests read: design 3's steps beside their primes",
    ),
];

/// The lattice's largest prime, the 270th.
const LAST_PRIME: u64 = 1733;

/// The lattice's primes: the first 270, 2 to 1733.
pub fn lattice_primes() -> BTreeSet<u64> {
    let mut out: Vec<u64> = Vec::with_capacity(LATTICE_PRIMES);
    for n in 2..=LAST_PRIME {
        if out.iter().all(|p| n % p != 0) {
            out.push(n);
        }
    }
    out.into_iter().collect()
}

/// Whether `path` holds the lattice's own data.
pub fn exempt(path: &str) -> bool {
    PRIMES_EXEMPT.iter().any(|(p, _)| {
        if p.ends_with('/') {
            path.starts_with(p)
        } else {
            path == *p
        }
    })
}

/// The findings of the data file at `path` holding `bytes`: one at the
/// first line of each object, array or CSV file that is a table of words
/// and lattice primes. JSON, TOML and CSV files are read, by extension in
/// any case, unless they hold the lattice's own data. A JSON or TOML file
/// that does not parse is a finding at the line where it stops, and a
/// file that is not UTF-8 is a finding at line 0.
pub fn primes(path: &str, bytes: &[u8], lattice: &BTreeSet<u64>) -> Vec<Finding> {
    let ext = path
        .rsplit_once('.')
        .map_or(String::new(), |(_, e)| e.to_ascii_lowercase());
    if exempt(path) || !matches!(ext.as_str(), "json" | "toml" | "csv") {
        return Vec::new();
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return vec![finding(path, 0, "not UTF-8")];
    };
    let read = match ext.as_str() {
        "json" => data::json(text).map_err(|at| (at, "not JSON")),
        "toml" => data::toml(text).map_err(|at| (at, "not TOML")),
        _ => Ok(data::csv(text)),
    };
    let node = match read {
        Ok(node) => node,
        Err((at, what)) => return vec![finding(path, line_of(text, at), what)],
    };
    let mut out = Vec::new();
    tables(&node, lattice, &mut |at| {
        out.push(finding(
            path,
            line_of(text, at),
            "words mapped to lattice primes",
        ));
    });
    out.sort();
    out.dedup();
    out
}

/// Whether `s` is a word or a phrase of words: letters, with single spaces
/// between them, and at least two letters.
pub(crate) fn is_word(s: &str) -> bool {
    let letters = s.chars().filter(|c| c.is_alphabetic()).count();
    letters >= 2
        && s.split(' ')
            .all(|w| !w.is_empty() && w.chars().all(char::is_alphabetic))
}

/// The integer a value holds: a JSON number or TOML integer, or a string
/// of decimal digits with no leading zero. `Some(None)` for an integer
/// that is negative or does not fit 64 bits; `None` for anything else.
fn integer(node: &Node) -> Option<Option<u64>> {
    match &node.value {
        Value::Int(n) => Some(*n),
        Value::Text(s)
            if s.bytes().all(|b| b.is_ascii_digit())
                && (s == "0" || (!s.is_empty() && !s.starts_with('0'))) =>
        {
            Some(s.parse().ok())
        }
        _ => None,
    }
}

/// Where a container pairs a word with a value.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Slot<'a> {
    /// An object's key and its value.
    Member,
    /// An object's key and a field of the object that is its value.
    Field(&'a str),
    /// Two cells of an array that is an element.
    Cells(usize, usize),
    /// Two fields of an object that is an element.
    Fields(&'a str, &'a str),
}

/// What one slot of a container pairs.
#[derive(Default)]
struct Tally {
    /// Words paired with lattice primes.
    words: BTreeSet<String>,
    /// Whether a word is paired with an integer that is not prime: below 2,
    /// too large, or with a lattice prime as a proper factor (so, up to
    /// 1733 squared, not prime at all).
    composite: bool,
}

impl Tally {
    fn add(&mut self, word: &str, value: &Node, lattice: &BTreeSet<u64>) {
        if !is_word(word) {
            return;
        }
        match integer(value) {
            None => {}
            Some(Some(n)) if n >= 2 && lattice.iter().all(|&p| p == n || n % p != 0) => {
                if lattice.contains(&n) {
                    self.words.insert(word.to_owned());
                }
            }
            Some(_) => self.composite = true,
        }
    }
}

/// Calls `found` with the offset of every container under `node`, itself
/// included, that is a table: one of its slots pairs at least
/// `TABLE_WORDS` distinct words with lattice primes and no word with an
/// integer that is not prime.
fn tables(node: &Node, lattice: &BTreeSet<u64>, found: &mut dyn FnMut(usize)) {
    let mut slots: BTreeMap<Slot<'_>, Tally> = BTreeMap::new();
    let mut children: Vec<&Node> = Vec::new();
    match &node.value {
        Value::Object(members) => {
            for (key, value) in members {
                slots
                    .entry(Slot::Member)
                    .or_default()
                    .add(key, value, lattice);
                if let Value::Object(fields) = &value.value {
                    for (field, inner) in fields {
                        slots
                            .entry(Slot::Field(field))
                            .or_default()
                            .add(key, inner, lattice);
                    }
                }
                children.push(value);
            }
        }
        Value::Array(items) => {
            for item in items {
                match &item.value {
                    Value::Array(cells) => {
                        for (i, a) in cells.iter().enumerate() {
                            let Value::Text(word) = &a.value else {
                                continue;
                            };
                            for (j, b) in cells.iter().enumerate().filter(|&(j, _)| j != i) {
                                slots
                                    .entry(Slot::Cells(i, j))
                                    .or_default()
                                    .add(word, b, lattice);
                            }
                        }
                    }
                    Value::Object(fields) => {
                        for (f, a) in fields {
                            let Value::Text(word) = &a.value else {
                                continue;
                            };
                            for (g, b) in fields.iter().filter(|(g, _)| g != f) {
                                slots
                                    .entry(Slot::Fields(f, g))
                                    .or_default()
                                    .add(word, b, lattice);
                            }
                        }
                    }
                    _ => {}
                }
                children.push(item);
            }
        }
        _ => {}
    }
    if slots
        .values()
        .any(|t| !t.composite && t.words.len() >= TABLE_WORDS)
    {
        found(node.at);
    }
    for child in children {
        tables(child, lattice, found);
    }
}
