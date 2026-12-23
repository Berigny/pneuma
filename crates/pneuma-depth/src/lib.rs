//! Shared-category depth. See `docs/spikes/codes-and-walks.md`, section 4,
//! design section 7 ("The exact half") and decision D5.
//!
//! A path is three slots (x1, x2, x3): the place's block x1, 1 to 26, and up
//! to two kind slots x2 and x3, each 1 to 26, or 0 when absent; x3 is 0
//! whenever x2 is. There are 26 + 26² + 26³ = 18,278 valid paths. A path's
//! z is x1 + 29·x2 + 29²·x3, distinct for every valid path.
//!
//! The shared depth of two different paths is the number of leading slots
//! they share, 0, 1 or 2, which is also the number of times 29 divides
//! z_a − z_b. Identical paths share all the slots they have, 1, 2 or 3.
//!
//! A path also has a number, 29²·x1 + 29·x2 + x3 (section 4.1). z weighs
//! the last slot most; the number weighs the first, so a place and every
//! place under it are exactly one range of numbers. It numbers paths and
//! nothing else: no term id and no record is given a place in it.
//!
//! The steps between two paths count the slots each has beyond those they
//! share (section 4.2). Shared depth is 1 for a block against its own kind
//! and for two kinds of kinds under different kinds of it; steps gives 1
//! for the first and 4 for the second.
//!
//! Integers only, never floating point.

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

use std::ops::RangeInclusive;

use pneuma_lattice::Place;

/// The number of valid paths.
pub const PATHS: usize = 26 + 26 * 26 + 26 * 26 * 26;

/// A valid path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Path([u8; 3]);

impl Path {
    /// The path (x1, x2, x3), if valid: x1 in 1 to 26, x2 and x3 in 0 to 26,
    /// and x3 = 0 whenever x2 = 0.
    pub fn new(x1: i64, x2: i64, x3: i64) -> Option<Path> {
        let slot = |x: i64, low: i64| (low..=26).contains(&x).then_some(x as u8);
        let (x1, x2, x3) = (slot(x1, 1)?, slot(x2, 0)?, slot(x3, 0)?);
        if x2 == 0 && x3 != 0 {
            return None;
        }
        Some(Path([x1, x2, x3]))
    }

    /// The path of a place: its block, then its kind slots.
    pub fn of_place(place: Place) -> Path {
        let mut slots = [0u8; 3];
        let category = place.category();
        let s = category.slots();
        slots[..s.len()].copy_from_slice(s);
        Path(slots)
    }

    /// (x1, x2, x3), with 0 for an absent slot.
    pub fn slots(self) -> [u8; 3] {
        self.0
    }

    /// The number of slots present: 1, 2 or 3.
    pub fn length(self) -> u8 {
        1 + u8::from(self.0[1] != 0) + u8::from(self.0[2] != 0)
    }

    /// z = x1 + 29·x2 + 29²·x3, from 1 to 22,646.
    pub fn z(self) -> u32 {
        let [x1, x2, x3] = self.0.map(u32::from);
        x1 + 29 * x2 + 29 * 29 * x3
    }

    /// The path's number, 841·x1 + 29·x2 + x3, from 841 to 22,646: distinct
    /// for every valid path, and in path order, so (1,0,0) is 841, (1,3,0)
    /// is 928 and (1,3,7) is 935. Where [`Path::z`] weighs the last slot
    /// most, this weighs the first.
    ///
    /// It orders places and nothing else: the difference of two numbers
    /// says nothing of how far apart two places lie ([`steps`] does).
    pub fn number(self) -> u16 {
        let [x1, x2, x3] = self.0.map(u16::from);
        29 * 29 * x1 + 29 * x2 + x3
    }

    /// The numbers of this place and of every place under it, and of no
    /// other path: from its own number to that number plus 840 for a block,
    /// plus 28 for a kind, and its own number alone for a kind of a kind.
    /// So (1,0,0) has 841 to 1,681 and (1,3,0) has 928 to 956.
    ///
    /// The range ends just before the next place beside this one would
    /// begin. Slots stop at 26, so its last few numbers belong to no path:
    /// the last path under (1,0,0) is (1,26,26), 1,621.
    pub fn range(self) -> RangeInclusive<u16> {
        let first = self.number();
        let span = match self.length() {
            1 => 29 * 29 - 1,
            2 => 29 - 1,
            _ => 0,
        };
        first..=first + span
    }

    /// Every valid path in path order: x1 ascending, then x2, then x3, with
    /// 0 (absent) before 1. So (1,0,0), (1,1,0), (1,1,1) … (1,1,26),
    /// (1,2,0) … (26,26,26). Each x1 owns 703 consecutive paths, and each
    /// (x1, x2) with x2 > 0 owns 27.
    pub fn all() -> Vec<Path> {
        let mut out = Vec::with_capacity(PATHS);
        for x1 in 1..=26 {
            out.push(Path([x1, 0, 0]));
            for x2 in 1..=26 {
                out.push(Path([x1, x2, 0]));
                for x3 in 1..=26 {
                    out.push(Path([x1, x2, x3]));
                }
            }
        }
        out
    }
}

/// The shared depth by leading slots: for two identical paths their length,
/// and for two different paths the number of leading slots they share (0 if
/// x1 differs, else 1 if x2 differs, else 2).
pub fn shared_depth(a: Path, b: Path) -> u8 {
    if a == b {
        return a.length();
    }
    a.0.iter()
        .zip(b.0.iter())
        .take_while(|(x, y)| x == y)
        .count() as u8
}

/// The steps between two paths through the place they share: the slots
/// each has beyond their shared leading slots, length(a) + length(b) −
/// 2·[`shared_depth`]. It is 0 for identical paths, 1 between a place and
/// one of its own kinds, 4 between two kinds of kinds under different kinds
/// of one block, and 6 at most.
///
/// Two blocks share no slot: their paths are as many steps apart as their
/// lengths added, whichever blocks they are, so steps says nothing about
/// which blocks are alike.
pub fn steps(a: Path, b: Path) -> u8 {
    a.length() + b.length() - 2 * shared_depth(a, b)
}

/// The shared depth by arithmetic: for two different paths, the number of
/// times 29 divides z_a − z_b; for two identical paths, their length.
///
/// This agrees with [`shared_depth`] because each slot difference lies
/// between −26 and 26 and is not 0 where the slots differ.
pub fn shared_depth_by_z(a: Path, b: Path) -> u8 {
    if a == b {
        return a.length();
    }
    times_29_divides(i64::from(a.z()) - i64::from(b.z()))
}

/// How many times 29 divides `n`, which must not be 0.
///
/// # Panics
///
/// If `n` is 0, which every power of 29 divides.
pub fn times_29_divides(mut n: i64) -> u8 {
    assert!(n != 0, "every power of 29 divides 0");
    let mut count = 0;
    while n % 29 == 0 {
        n /= 29;
        count += 1;
    }
    count
}
