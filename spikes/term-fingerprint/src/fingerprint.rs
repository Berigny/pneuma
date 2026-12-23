//! The fingerprint and the map of fingerprints by record id.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use pneuma_recall::{terms, TermId};
use pneuma_vault::Key;

/// The number of positions: the bits of a term id's first eight bytes.
pub const POSITIONS: u32 = 64;

/// A term id's first eight bytes as one number, the first byte highest.
/// Position `p`, 0 to 63, is the bit worth 2^p of it. The id's other
/// eight bytes are not read.
pub fn head(id: &TermId) -> u64 {
    let bytes = id.as_bytes();
    let mut first = [0u8; 8];
    first.copy_from_slice(&bytes[..8]);
    u64::from_be_bytes(first)
}

/// The distinct term ids of a text under a term key: term normaliser v1's
/// terms (`pneuma_recall::terms`), each as its keyed id.
pub fn term_ids(key: &Key, text: &str) -> BTreeSet<TermId> {
    terms(text).iter().map(|t| TermId::of(key, t)).collect()
}

/// A record's fingerprint: 64 bits, each the vote of its distinct term
/// ids. It holds no word and no term id, and many sets of ids give the
/// same one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fingerprint(u64);

impl Fingerprint {
    /// The fingerprint of a set of term ids, or `None` for no ids: a
    /// record with no words has none, as the test model gives two such
    /// records no similarity. Each id votes once, with its [`head`].
    pub fn of_ids(ids: &BTreeSet<TermId>) -> Option<Fingerprint> {
        Fingerprint::of_votes(ids.iter().map(head))
    }

    /// The fingerprint of these votes, one for each distinct term id: the
    /// id's first eight bytes as a number. `None` for no votes.
    ///
    /// For each position the sum starts at 0, gains 1 for each vote whose
    /// bit there is set and loses 1 for each whose bit is clear. The
    /// fingerprint's bit is set where the sum is above 0, so a tie leaves
    /// it clear.
    pub fn of_votes(votes: impl IntoIterator<Item = u64>) -> Option<Fingerprint> {
        let mut sums = [0i64; POSITIONS as usize];
        let mut any = false;
        for vote in votes {
            any = true;
            for (p, sum) in sums.iter_mut().enumerate() {
                if vote >> p & 1 == 1 {
                    *sum += 1;
                } else {
                    *sum -= 1;
                }
            }
        }
        let mut bits = 0u64;
        for (p, sum) in sums.iter().enumerate() {
            if *sum > 0 {
                bits |= 1 << p;
            }
        }
        any.then_some(Fingerprint(bits))
    }

    /// The fingerprint of a text's distinct term ids under a term key.
    pub fn of_text(key: &Key, text: &str) -> Option<Fingerprint> {
        Fingerprint::of_ids(&term_ids(key, text))
    }

    /// The 64 bits as one number.
    pub fn bits(self) -> u64 {
        self.0
    }

    /// The fingerprint these 64 bits are.
    pub fn from_bits(bits: u64) -> Fingerprint {
        Fingerprint(bits)
    }

    /// How many of the 64 bits differ, 0 to 64. It is a count of differing
    /// bits and nothing more: it obeys no tree rule, so it never groups
    /// records (`tests/fingerprint.rs`, `the_tree_rule_fails_on_sampled_triples`).
    pub fn differing_bits(self, other: Fingerprint) -> u32 {
        (self.0 ^ other.0).count_ones()
    }

    /// The fingerprint as 16 lowercase hex digits, the highest bit first.
    pub fn to_hex(self) -> String {
        format!("{:016x}", self.0)
    }

    /// The fingerprint 16 lowercase hex digits write.
    pub fn from_hex(hex: &str) -> Option<Fingerprint> {
        let plain = hex.len() == 16
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if !plain {
            return None;
        }
        u64::from_str_radix(hex, 16).ok().map(Fingerprint)
    }

    /// The eight bytes a store would hold, the highest first.
    pub fn to_bytes(self) -> [u8; 8] {
        self.0.to_be_bytes()
    }
}

/// A fingerprint is formatted as its hex, which names no word.
impl fmt::Debug for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Fingerprint({})", self.to_hex())
    }
}

/// Fingerprints by record id, in memory. It is derived: built again from
/// the same records it is the same map, and a record erased from it leaves
/// nothing behind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fingerprints {
    by_id: BTreeMap<String, Fingerprint>,
}

impl Fingerprints {
    /// An empty map.
    pub fn new() -> Fingerprints {
        Fingerprints::default()
    }

    /// The map of `records`, each a record id and its text, under a term
    /// key. A record with no words is left out, and a later record of the
    /// same id replaces an earlier one.
    pub fn build<'a>(
        key: &Key,
        records: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Fingerprints {
        let mut out = Fingerprints::new();
        for (id, text) in records {
            if let Some(f) = Fingerprint::of_text(key, text) {
                out.insert(id, f);
            }
        }
        out
    }

    /// Hold a record's fingerprint, replacing any it had.
    pub fn insert(&mut self, id: &str, f: Fingerprint) {
        self.by_id.insert(id.to_owned(), f);
    }

    /// Take a record's fingerprint out; whether it held one.
    pub fn erase(&mut self, id: &str) -> bool {
        self.by_id.remove(id).is_some()
    }

    /// A record's fingerprint, if it holds one.
    pub fn get(&self, id: &str) -> Option<Fingerprint> {
        self.by_id.get(id).copied()
    }

    /// The number of fingerprints held.
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    /// Whether it holds none.
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    /// The fingerprints' own bytes: eight for each record.
    pub fn bytes(&self) -> usize {
        self.by_id.len() * 8
    }

    /// Every fingerprint compared with `q`, with no approximate index:
    /// those within `at_most` differing bits, fewest first, then by record
    /// id ascending as bytes, at most `limit`. What it gives are
    /// candidates for the `inferred[]` list and nothing else: never a hit.
    pub fn near(&self, q: Fingerprint, at_most: u32, limit: usize) -> Vec<(String, u32)> {
        let mut found: Vec<(u32, &String)> = self
            .by_id
            .iter()
            .map(|(id, f)| (q.differing_bits(*f), id))
            .filter(|(bits, _)| *bits <= at_most)
            .collect();
        found.sort();
        found
            .into_iter()
            .take(limit)
            .map(|(bits, id)| (id.clone(), bits))
            .collect()
    }
}
