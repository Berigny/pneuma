//! Positions, categories, places and steps (spec section 0).

use std::fmt;

use crate::{BLOCKS, MAX_DEPTH, PRIMES, SLOTS};

/// One of a block's ten positions: 0 constraint, 1 adaptation, 2 to 9 nodes 0 to 7.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position(u8);

impl Position {
    /// Position 0: a constraint item exists.
    pub const CONSTRAINT: Position = Position(0);
    /// Position 1: an adaptation item exists.
    pub const ADAPTATION: Position = Position(1);

    /// The position at index 0 to 9.
    pub const fn new(index: u8) -> Option<Position> {
        if index < 10 {
            Some(Position(index))
        } else {
            None
        }
    }

    /// Node k, 0 to 7, which is position k + 2.
    ///
    /// # Panics
    ///
    /// If k is 8 or more.
    pub const fn node(k: u8) -> Position {
        assert!(k < 8, "nodes are 0 to 7");
        Position(k + 2)
    }

    /// The position's index, 0 to 9.
    pub fn index(self) -> u8 {
        self.0
    }

    /// The node number, 0 to 7, or `None` for constraint and adaptation.
    pub fn node_number(self) -> Option<u8> {
        self.0.checked_sub(2)
    }

    /// Constraint or adaptation: the centre, which is not a node.
    pub fn is_centre(self) -> bool {
        self.0 < 2
    }

    /// A rest node: 0, 2, 4 or 6.
    pub fn is_rest(self) -> bool {
        matches!(self.node_number(), Some(0 | 2 | 4 | 6))
    }

    /// A step node: 1 or 5.
    pub fn is_step(self) -> bool {
        matches!(self.node_number(), Some(1 | 5))
    }

    /// An exit node: 3 or 7, the only way out of a category.
    pub fn is_exit(self) -> bool {
        matches!(self.node_number(), Some(3 | 7))
    }

    /// The ten positions in order.
    pub fn all() -> impl Iterator<Item = Position> {
        (0..10).map(Position)
    }
}

/// A category: the core (block 0), a block 1 to 26, or a kind one or two
/// slots below a block. Written as its address: `b0`, `b12`, `b12-s3`,
/// `b12-s3-s5`.
///
/// Categories order as their paths do: by block, then by slot, a category
/// before its kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Category {
    // The slots after `len` are 0, and every real slot is 1 or more, so the
    // derived order is the order of the paths.
    slots: [u8; MAX_DEPTH],
    len: u8,
}

impl Category {
    /// The core, block 0. It has no kinds and is never a place.
    pub const CORE: Category = Category {
        slots: [0, 0, 0],
        len: 1,
    };

    /// Block 0 to 26.
    pub fn block(block: u8) -> Option<Category> {
        (block < BLOCKS).then_some(Category {
            slots: [block, 0, 0],
            len: 1,
        })
    }

    /// The category with these slots: a block, then up to two kind slots,
    /// each 1 to 26. The core has no kinds.
    pub fn from_slots(slots: &[u8]) -> Option<Category> {
        let (&block, kinds) = slots.split_first()?;
        if slots.len() > MAX_DEPTH || block >= BLOCKS || (block == 0 && !kinds.is_empty()) {
            return None;
        }
        if kinds.iter().any(|&s| !(1..=SLOTS).contains(&s)) {
            return None;
        }
        let mut out = [0; MAX_DEPTH];
        out[..slots.len()].copy_from_slice(slots);
        Some(Category {
            slots: out,
            len: slots.len() as u8,
        })
    }

    /// Kind `slot` of this category, if the path has room for it.
    pub fn kind(self, slot: u8) -> Option<Category> {
        let mut slots = self.slots().to_vec();
        slots.push(slot);
        Category::from_slots(&slots)
    }

    /// Reads an address: `b` and a block 0 to 26, then zero, one or two of
    /// `-s` and a slot 1 to 26, in ASCII decimal without leading zeros, and
    /// nothing else. The core has no kinds.
    pub fn parse(text: &str) -> Option<Category> {
        let rest = text.strip_prefix('b')?;
        let mut parts = rest.split("-s");
        let mut slots = vec![number(parts.next()?)?];
        for part in parts {
            if slots.len() == MAX_DEPTH {
                return None;
            }
            slots.push(number(part)?);
        }
        Category::from_slots(&slots)
    }

    /// The path: the block, then the kind slots.
    pub fn slots(&self) -> &[u8] {
        &self.slots[..usize::from(self.len)]
    }

    /// 1 for the core and the blocks, 2 or 3 for kinds.
    pub fn depth(self) -> usize {
        usize::from(self.len)
    }

    /// The block at the top of the path.
    pub fn top_block(self) -> u8 {
        self.slots[0]
    }

    /// The top block as a category.
    pub fn top(self) -> Category {
        Category {
            slots: [self.slots[0], 0, 0],
            len: 1,
        }
    }

    pub fn is_core(self) -> bool {
        self == Category::CORE
    }

    /// A block of the lattice (the core included), not a kind.
    pub fn is_lattice(self) -> bool {
        self.len == 1
    }

    /// The category this kind sits in; `None` for the core and the blocks.
    pub fn parent(self) -> Option<Category> {
        Category::from_slots(&self.slots()[..self.depth().checked_sub(1).filter(|&n| n > 0)?])
    }

    /// The path's categories from the top block down to this one.
    pub fn lineage(self) -> impl Iterator<Item = Category> {
        (1..=self.depth()).filter_map(move |n| Category::from_slots(&self.slots()[..n]))
    }

    /// The prime at a position: P[10s + i], where s is the block for a
    /// lattice category and the last slot for a kind.
    pub fn prime(self, position: Position) -> u32 {
        let last = self.slots()[self.depth() - 1];
        PRIMES[10 * usize::from(last) + usize::from(position.index())]
    }

    /// The facet id at a position, in the dictionary that holds this
    /// category: `bN.p<i>` in the lattice, `sM.p<i>` in a kinds dictionary.
    pub fn facet(self, position: Position) -> String {
        let last = self.slots()[self.depth() - 1];
        let letter = if self.is_lattice() { 'b' } else { 's' };
        format!("{letter}{last}.p{}", position.index())
    }

    /// The step at a position.
    pub fn step(self, position: Position) -> Step {
        Step {
            category: self,
            position,
        }
    }
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "b{}", self.slots[0])?;
        for s in &self.slots()[1..] {
            write!(f, "-s{s}")?;
        }
        Ok(())
    }
}

/// A place: any category but the core. A record has one place, and its
/// "also" entries are places too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place(Category);

impl Place {
    /// The category as a place, unless it is the core.
    pub fn new(category: Category) -> Option<Place> {
        (!category.is_core()).then_some(Place(category))
    }

    /// Reads a place's address, such as `b12-s3`.
    pub fn parse(text: &str) -> Option<Place> {
        Place::new(Category::parse(text)?)
    }

    pub fn category(self) -> Category {
        self.0
    }
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// One position of one category, written `b1.p2` or `b12-s3.p2`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Step {
    pub category: Category,
    pub position: Position,
}

impl Step {
    /// Reads a step: a category's address, `.p` and one ASCII digit, and
    /// nothing else.
    pub fn parse(text: &str) -> Option<Step> {
        let (address, position) = text.rsplit_once(".p")?;
        let &[digit] = position.as_bytes() else {
            return None;
        };
        if !digit.is_ascii_digit() {
            return None;
        }
        Some(Step {
            category: Category::parse(address)?,
            position: Position::new(digit - b'0')?,
        })
    }

    /// The lattice step whose prime is `prime`. Primes name steps only in
    /// the lattice; kinds dictionaries reuse them.
    pub fn from_lattice_prime(prime: u64) -> Option<Step> {
        let n = PRIMES
            .binary_search_by(|&p| u64::from(p).cmp(&prime))
            .ok()?;
        let block = Category::block((n / 10) as u8)?;
        Some(block.step(Position::new((n % 10) as u8)?))
    }

    /// The step's prime, in the dictionary that holds its category.
    pub fn prime(self) -> u32 {
        self.category.prime(self.position)
    }

    /// The step's facet id, in the dictionary that holds its category.
    pub fn facet(self) -> String {
        self.category.facet(self.position)
    }
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.p{}", self.category, self.position.index())
    }
}

/// An ASCII decimal number without a leading zero, at most two digits.
fn number(text: &str) -> Option<u8> {
    let bytes = text.as_bytes();
    if bytes.is_empty() || bytes.len() > 2 || !bytes.iter().all(u8::is_ascii_digit) {
        return None;
    }
    if bytes.len() > 1 && bytes[0] == b'0' {
        return None;
    }
    bytes.iter().try_fold(0u8, |n, d| Some(n * 10 + (d - b'0')))
}
