//! What a record's counts still lack for a named grade (contract section
//! 11): a candidate that explains and decides nothing. No grade, rule,
//! order, tool result or screen reads it.

use crate::error::GradeError;
use crate::grade::Grade;
use crate::level::{Counts, Factor, Item, Level};

/// A part of what a record still needs: an item of one of the four counts,
/// or of either half of constraint-and-adaptation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Need {
    /// An intact item.
    Intact,
    /// A linked item.
    Linked,
    /// A constraint item, which no adaptation item stands in for: the
    /// constraint half is empty.
    Constraint,
    /// An adaptation item, which no constraint item stands in for: the
    /// adaptation half is empty.
    Adaptation,
    /// An item of either half.
    Either,
}

impl Need {
    /// The five, the four counts in [`Counts`]' order, then either half.
    pub const ALL: [Need; 5] = [
        Need::Intact,
        Need::Linked,
        Need::Constraint,
        Need::Adaptation,
        Need::Either,
    ];

    /// The need's name, as section 11.2's table and the vectors write it.
    pub fn name(self) -> &'static str {
        match self {
            Need::Intact => "intact",
            Need::Linked => "linked",
            Need::Constraint => "constraint",
            Need::Adaptation => "adaptation",
            Need::Either => "either",
        }
    }

    /// Whether an item of this kind fills the need: a kind of its own
    /// count, and of either half for [`Need::Either`].
    pub fn takes(self, item: Item) -> bool {
        let factor = item.factor();
        match self {
            Need::Intact => factor == Factor::Intact,
            Need::Linked => factor == Factor::Linked,
            Need::Constraint => factor == Factor::Constraint,
            Need::Adaptation => factor == Factor::Adaptation,
            Need::Either => factor == Factor::Constraint || factor == Factor::Adaptation,
        }
    }
}

/// The fewest more items a record's counts need for a counted grade, part
/// by part ([`needs`]). Every number is 6 at most.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Needs {
    /// More intact items.
    pub intact: u32,
    /// More linked items.
    pub linked: u32,
    /// 1 while the constraint half is empty, else 0.
    pub constraint: u32,
    /// 1 while the adaptation half is empty, else 0.
    pub adaptation: u32,
    /// More items of either half, once neither is empty.
    pub either: u32,
}

impl Needs {
    /// The number of items one part needs.
    pub fn of(&self, need: Need) -> u32 {
        match need {
            Need::Intact => self.intact,
            Need::Linked => self.linked,
            Need::Constraint => self.constraint,
            Need::Adaptation => self.adaptation,
            Need::Either => self.either,
        }
    }

    /// The fewest more items in all: 18 at most.
    pub fn total(&self) -> u32 {
        Need::ALL.into_iter().map(|n| self.of(n)).sum()
    }

    /// The item kinds that can fill what is short, in section 1.1's order.
    pub fn kinds(&self) -> Vec<Item> {
        Item::ALL
            .into_iter()
            .filter(|i| Need::ALL.into_iter().any(|n| self.of(n) > 0 && n.takes(*i)))
            .collect()
    }

    /// The label (section 11.2): among [`Needs::kinds`], those only the
    /// person's later acts give. It names them and asks no one for them.
    pub fn persons_acts(&self) -> Vec<Item> {
        self.kinds()
            .into_iter()
            .filter(|i| i.persons_act())
            .collect()
    }
}

/// The level a counted grade's lowest level is, or `not-counted` for
/// Disputed, which no count gives.
fn level_of(target: Grade) -> Result<Level, GradeError> {
    match target {
        Grade::Collapsed => Ok(Level::L0),
        Grade::Thin => Ok(Level::L1),
        Grade::Established => Ok(Level::L2),
        Grade::Durable => Ok(Level::L3),
        Grade::Disputed => Err(GradeError::NotCounted),
    }
}

/// What `floor` still lacks of `have`, never below 0. A floor is 6 at most,
/// so a count too wide for 32 bits is past it.
fn short(floor: u32, have: u64) -> u32 {
    u32::try_from(have).map_or(0, |have| floor.saturating_sub(have))
}

/// The fewest more items a record's counts need before the count gives the
/// grade `target` or a higher one (section 11.1).
///
/// The lowest level sets the grade, so each factor must reach the target's
/// level by itself. Intact and linked need the level's lowest count, less
/// the count. Constraint-and-adaptation is 0 while either half is empty,
/// so each empty half needs one item of its own; `either` is what the sum
/// then still lacks, in items of either half. A target of Collapsed needs
/// nothing, and a target of Disputed is refused as `not-counted`.
///
/// It reads the counts and gives numbers: it changes no count and no
/// grade, and nothing in this crate calls it.
pub fn needs(c: &Counts, target: Grade) -> Result<Needs, GradeError> {
    let floor = level_of(target)?.floor();
    if floor == 0 {
        return Ok(Needs::default());
    }
    let halves = u64::from(c.constraint.max(1)) + u64::from(c.adaptation.max(1));
    Ok(Needs {
        intact: floor.saturating_sub(c.intact),
        linked: floor.saturating_sub(c.linked),
        constraint: u32::from(c.constraint == 0),
        adaptation: u32::from(c.adaptation == 0),
        either: short(floor, halves),
    })
}
