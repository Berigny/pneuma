//! The counted grade and the recall tier (contract section 3; design 5).

use crate::level::{Level, Levels};

/// A record's grade, in DSS's order, lowest first, so that `<` compares
/// grades: Collapsed, Thin, Disputed, Established, Durable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Grade {
    /// Lowest level 0: kept for audit, never recalled.
    Collapsed,
    /// Lowest level 1.
    Thin,
    /// Thin while a standing contradiction names it. Never a counted grade.
    Disputed,
    /// Lowest level 2.
    Established,
    /// Lowest level 3.
    Durable,
}

impl Grade {
    /// The five, lowest first.
    pub const ALL: [Grade; 5] = [
        Grade::Collapsed,
        Grade::Thin,
        Grade::Disputed,
        Grade::Established,
        Grade::Durable,
    ];

    /// The grade's name, as the profile's grade events and the vectors
    /// write it.
    pub fn name(self) -> &'static str {
        match self {
            Grade::Collapsed => "collapsed",
            Grade::Thin => "thin",
            Grade::Disputed => "disputed",
            Grade::Established => "established",
            Grade::Durable => "durable",
        }
    }

    /// The grade with this name.
    pub fn from_name(name: &str) -> Option<Grade> {
        Grade::ALL.into_iter().find(|g| g.name() == name)
    }

    /// One place down DSS's order: Durable to Established, Established to
    /// Disputed, Disputed to Thin, Thin to Collapsed; Collapsed stays. A
    /// final grade never steps down from Disputed, since a standing
    /// supersession blocks the mark, but the order is kept whole
    /// (reading 20).
    pub fn step_down(self) -> Grade {
        match self {
            Grade::Durable => Grade::Established,
            Grade::Established => Grade::Disputed,
            Grade::Disputed => Grade::Thin,
            Grade::Thin | Grade::Collapsed => Grade::Collapsed,
        }
    }
}

/// The counted grade: the lowest level sets it, so no factor makes up for
/// another. Level 0 is Collapsed, 1 Thin, 2 Established, 3 Durable; it is
/// never Disputed.
pub fn counted_grade(l: &Levels) -> Grade {
    match l.lowest() {
        Level::L0 => Grade::Collapsed,
        Level::L1 => Grade::Thin,
        Level::L2 => Grade::Established,
        Level::L3 => Grade::Durable,
    }
}

/// Where a grade sorts in recall, highest first (design 5; design 7 orders
/// by tier first): none for Collapsed, 1 for Thin and Disputed, 2 for
/// Established, 3 for Durable.
pub fn tier(g: Grade) -> Option<u8> {
    match g {
        Grade::Collapsed => None,
        Grade::Thin | Grade::Disputed => Some(1),
        Grade::Established => Some(2),
        Grade::Durable => Some(3),
    }
}
