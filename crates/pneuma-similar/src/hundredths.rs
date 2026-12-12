//! Whole hundredths (contract section 2): the only form of a similarity
//! score other crates see.

use crate::model::Entry;

/// A score from 0 to 100, rounded down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hundredths(u8);

impl Hundredths {
    /// No similarity.
    pub const ZERO: Hundredths = Hundredths(0);
    /// The same direction.
    pub const FULL: Hundredths = Hundredths(100);

    /// `n` hundredths, or `None` above 100.
    pub fn new(n: u8) -> Option<Hundredths> {
        (n <= 100).then_some(Hundredths(n))
    }

    /// The number of hundredths, 0 to 100.
    pub fn get(self) -> u8 {
        self.0
    }
}

/// The exact hundredths of two entries (section 2): the largest h with
/// h² · |a|² · |b|² ≤ 10,000 · (a · b)², and 0 when either entry has no
/// words. A shorter entry reads as zeros past its end.
///
/// Each entry adds up to at most `MAX_WORDS`, 2^24, so every count, square
/// and dot product is below 2^48 and both sides below 2^111: the sums fit
/// in 64 bits and the products in 128.
pub fn hundredths(a: &Entry, b: &Entry) -> Hundredths {
    let (a, b) = (a.counts(), b.counts());
    let (mut dot, mut aa, mut bb) = (0u64, 0u64, 0u64);
    for i in 0..a.len().max(b.len()) {
        let x = u64::from(a.get(i).copied().unwrap_or(0));
        let y = u64::from(b.get(i).copied().unwrap_or(0));
        dot += x * y;
        aa += x * x;
        bb += y * y;
    }
    if aa == 0 || bb == 0 {
        return Hundredths::ZERO;
    }
    let dot = u128::from(dot);
    // h² ≤ n / d holds for a whole h exactly when h² ≤ ⌊n / d⌋, so h is the
    // whole square root of the quotient; Cauchy-Schwarz keeps it at most 100.
    let quotient = 10_000 * dot * dot / (u128::from(aa) * u128::from(bb));
    Hundredths(quotient.isqrt() as u8)
}
