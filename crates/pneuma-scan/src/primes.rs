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

/// The most cells of a row, or fields of an element, that the check pairs:
/// a bound on its work, which grows with the words of a row times its
/// integers.
pub const ROW_CELLS: usize = 256;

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
    read(path, bytes, lattice).0
}

/// How many slots the check opens for the data file at `path` holding
/// `bytes`, over all its containers: a measure of its work, which grows
/// with the pairs of words and integers it reads, never with the square of
/// a row's width.
pub fn slots(path: &str, bytes: &[u8], lattice: &BTreeSet<u64>) -> usize {
    read(path, bytes, lattice).1
}

/// The findings of `primes`, and the slots of `slots`.
fn read(path: &str, bytes: &[u8], lattice: &BTreeSet<u64>) -> (Vec<Finding>, usize) {
    let ext = path
        .rsplit_once('.')
        .map_or(String::new(), |(_, e)| e.to_ascii_lowercase());
    if exempt(path) || !matches!(ext.as_str(), "json" | "toml" | "csv") {
        return (Vec::new(), 0);
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return (vec![finding(path, 0, "not UTF-8")], 0);
    };
    let read = match ext.as_str() {
        "json" => data::json(text).map_err(|at| (at, "not JSON")),
        "toml" => data::toml(text).map_err(|at| (at, "not TOML")),
        _ => Ok(data::csv(text)),
    };
    let node = match read {
        Ok(node) => node,
        Err((at, what)) => return (vec![finding(path, line_of(text, at), what)], 0),
    };
    let mut ats = Vec::new();
    let mut opened = 0;
    tables(&node, lattice, &mut opened, &mut |at| ats.push(at));
    ats.sort_unstable();
    ats.dedup();
    // One pass over the text for every table's line, so a file with a
    // table in every container costs no more than reading it.
    let (mut breaks, mut from) = (0usize, 0);
    let mut out = Vec::new();
    for at in ats {
        breaks += text.as_bytes()[from..at]
            .iter()
            .filter(|&&b| b == b'\n')
            .count();
        from = at;
        let line = u32::try_from(breaks + 1).unwrap_or(u32::MAX);
        out.push(finding(path, line, "words mapped to lattice primes"));
    }
    out.dedup();
    (out, opened)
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

/// The first `ROW_CELLS` of `items`, by index: those holding a word, and
/// those holding an integer. Only these pairs can feed a slot, so the
/// others open none.
fn words_and_integers<T>(
    items: &[T],
    value: impl Fn(&T) -> &Node,
) -> (Vec<(usize, &str)>, Vec<usize>) {
    let mut words = Vec::new();
    let mut integers = Vec::new();
    for (k, item) in items.iter().take(ROW_CELLS).enumerate() {
        let node = value(item);
        match &node.value {
            Value::Text(word) if is_word(word) => words.push((k, word.as_str())),
            _ if integer(node).is_some() => integers.push(k),
            _ => {}
        }
    }
    (words, integers)
}

/// Calls `found` with the offset of every container under `node`, itself
/// included, that is a table: one of its slots pairs at least
/// `TABLE_WORDS` distinct words with lattice primes and no word with an
/// integer that is not prime. Adds to `opened` the slots each container
/// opens.
fn tables(node: &Node, lattice: &BTreeSet<u64>, opened: &mut usize, found: &mut dyn FnMut(usize)) {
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
                        let (words, integers) = words_and_integers(cells, |c| c);
                        for &(i, word) in &words {
                            for &j in &integers {
                                slots
                                    .entry(Slot::Cells(i, j))
                                    .or_default()
                                    .add(word, &cells[j], lattice);
                            }
                        }
                    }
                    Value::Object(fields) => {
                        let (words, integers) = words_and_integers(fields, |(_, v)| v);
                        for &(i, word) in &words {
                            // A name given twice pairs with itself in no slot.
                            for &j in integers.iter().filter(|&&j| fields[j].0 != fields[i].0) {
                                let (f, g) = (&fields[i].0, &fields[j]);
                                slots
                                    .entry(Slot::Fields(f, &g.0))
                                    .or_default()
                                    .add(word, &g.1, lattice);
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
    *opened += slots.len();
    if slots
        .values()
        .any(|t| !t.composite && t.words.len() >= TABLE_WORDS)
    {
        found(node.at);
    }
    for child in children {
        tables(child, lattice, opened, found);
    }
}
