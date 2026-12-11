//! Display values and the score (contract section 2.1; design 5). They are
//! shown only: no rule reads them and no order uses them, so nothing else
//! in this crate calls into this module.

use crate::level::Levels;

/// The score at levels (3, 3, 3), 6 × 7 × 8, and only there: the full
/// score, which displays may show; never a gate.
pub const FULL_SCORE: u16 = 336;

/// Each factor's display value by level: intact, linked, constraint-and-adaptation.
const VALUES: [[u8; 4]; 3] = [[0, 2, 4, 6], [0, 2, 4, 7], [0, 2, 5, 8]];

/// The three display values, intact first.
pub fn values(l: &Levels) -> [u8; 3] {
    let [a, b, c] = l.triple();
    [
        VALUES[0][usize::from(a.value())],
        VALUES[1][usize::from(b.value())],
        VALUES[2][usize::from(c.value())],
    ]
}

/// The score: the three display values multiplied. Over the 64 triples it
/// takes 24 values.
pub fn score(l: &Levels) -> u16 {
    let [a, b, c] = values(l);
    u16::from(a) * u16::from(b) * u16::from(c)
}
