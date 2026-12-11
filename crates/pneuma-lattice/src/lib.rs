//! The lattice: 27 blocks of ten primes, the categories and steps that name
//! them, the routes between categories, and the dictionaries that hold their
//! primes. See `docs/spikes/codes-and-walks.md`, sections 0 to 3, and design
//! section 3.
//!
//! Block b, position i holds prime P[10b + i], with P[0] = 2. Position 0 is
//! constraint, 1 is adaptation (together the centre), 2 to 5 are write-path nodes 0 to
//! 3 and 6 to 9 are read-path nodes 4 to 7.
//!
//! - [`Category`], [`Place`], [`Position`] and [`Step`] name the lattice's
//!   parts; [`route_outward`] is R9's routes.
//! - [`dictionaries`] builds `pneuma-lattice/0` and the 702 kinds
//!   dictionaries by rule, as canonical text, and loads each through
//!   `evidence_coordinate::Dictionary::parse`, unchanged.
//!
//! A prime stands for a category's position, never for a word.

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

pub mod category;
pub mod dictionaries;
pub mod routes;

pub use category::{Category, Place, Position, Step};
pub use dictionaries::{Dictionaries, DictionaryName, LATTICE_PROFILE};
pub use routes::{lattice_routes, route_outward};

/// Blocks in the lattice: the core, six modes, twelve pairs and eight trios.
pub const BLOCKS: u8 = 27;

/// Positions in a block: constraint, adaptation and nodes 0 to 7.
pub const POSITIONS: u8 = 10;

/// Kind slots under a category.
pub const SLOTS: u8 = 26;

/// A place is at most three slots deep: a block and two kind slots.
pub const MAX_DEPTH: usize = 3;

/// The first 270 primes, P[0] = 2 to P[269] = 1733.
pub const PRIMES: [u32; 270] = first_primes();

/// The prime after the lattice's last, which no pneuma dictionary holds.
pub const NEXT_PRIME: u32 = 1741;

const fn first_primes() -> [u32; 270] {
    let mut out = [0u32; 270];
    let mut found = 0;
    let mut c = 2u32;
    while found < out.len() {
        let mut is_prime = true;
        let mut j = 0;
        while j < found {
            let p = out[j];
            if p * p > c {
                break;
            }
            if c.is_multiple_of(p) {
                is_prime = false;
                break;
            }
            j += 1;
        }
        if is_prime {
            out[found] = c;
            found += 1;
        }
        c += 1;
    }
    out
}

/// One of the six modes, in block order. Mode b is opposite mode b + 3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mode {
    Text = 1,
    Images = 2,
    Sound = 3,
    Motion = 4,
    Measurements = 5,
    Actions = 6,
}

impl Mode {
    /// The six modes in block order.
    pub const ALL: [Mode; 6] = [
        Mode::Text,
        Mode::Images,
        Mode::Sound,
        Mode::Motion,
        Mode::Measurements,
        Mode::Actions,
    ];

    /// The mode's block, 1 to 6.
    pub fn block(self) -> u8 {
        self as u8
    }

    /// The mode whose block is `block`.
    pub fn from_block(block: u8) -> Option<Mode> {
        Mode::ALL.get(usize::from(block).checked_sub(1)?).copied()
    }

    /// The mode's plain name, such as `Text`.
    pub fn name(self) -> &'static str {
        match self {
            Mode::Text => "Text",
            Mode::Images => "Images",
            Mode::Sound => "Sound",
            Mode::Motion => "Motion",
            Mode::Measurements => "Measurements",
            Mode::Actions => "Actions",
        }
    }

    /// The mode with this plain name.
    pub fn from_name(name: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.name() == name)
    }

    /// The opposite mode: Text and Motion, Images and Measurements, Sound
    /// and Actions. Opposites are never blended.
    pub fn opposite(self) -> Mode {
        Mode::ALL[(usize::from(self.block()) + 2) % 6]
    }
}

/// The twelve pairs, by block: two modes that are not opposite.
pub const PAIRS: [(u8, [Mode; 2]); 12] = {
    use Mode::*;
    [
        (7, [Images, Sound]),
        (8, [Images, Actions]),
        (9, [Sound, Measurements]),
        (10, [Measurements, Actions]),
        (11, [Text, Sound]),
        (12, [Text, Actions]),
        (13, [Sound, Motion]),
        (14, [Motion, Actions]),
        (15, [Text, Images]),
        (16, [Text, Measurements]),
        (17, [Images, Motion]),
        (18, [Motion, Measurements]),
    ]
};

/// The eight trios, by block: one mode from each opposite pair.
pub const TRIOS: [(u8, [Mode; 3]); 8] = {
    use Mode::*;
    [
        (19, [Text, Images, Sound]),
        (20, [Text, Images, Actions]),
        (21, [Text, Sound, Measurements]),
        (22, [Text, Measurements, Actions]),
        (23, [Images, Sound, Motion]),
        (24, [Images, Motion, Actions]),
        (25, [Sound, Motion, Measurements]),
        (26, [Motion, Measurements, Actions]),
    ]
};

/// What a block is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockKind {
    Core,
    Mode,
    Pair,
    Trio,
}

/// What block `block` is, or `None` past block 26.
pub fn block_kind(block: u8) -> Option<BlockKind> {
    match block {
        0 => Some(BlockKind::Core),
        1..=6 => Some(BlockKind::Mode),
        7..=18 => Some(BlockKind::Pair),
        19..=26 => Some(BlockKind::Trio),
        _ => None,
    }
}

/// The modes a block holds: none for the core, one for a mode, two for a
/// pair, three for a trio.
pub fn modes_of(block: u8) -> &'static [Mode] {
    const SINGLE: [[Mode; 1]; 6] = [
        [Mode::Text],
        [Mode::Images],
        [Mode::Sound],
        [Mode::Motion],
        [Mode::Measurements],
        [Mode::Actions],
    ];
    match block {
        1..=6 => &SINGLE[usize::from(block) - 1],
        7..=18 => &PAIRS[usize::from(block) - 7].1,
        19..=26 => &TRIOS[usize::from(block) - 19].1,
        _ => &[],
    }
}

/// A block's plain name: `Core`, `Text`, `Text+Actions` and so on.
pub fn block_name(block: u8) -> String {
    if block == 0 {
        return "Core".to_string();
    }
    let names: Vec<&str> = modes_of(block).iter().map(|m| m.name()).collect();
    names.join("+")
}
