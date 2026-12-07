//! The default place (contract section 2).

use pneuma_lattice::{modes_of, Category, Mode, Place, BLOCKS};
use pneuma_walks::Open;

use crate::media::Part;
use crate::types::{Reading, TypeList};

/// Where a record none of whose parts gives a mode is placed (reading 7).
pub const FALLBACK: Mode = Mode::Text;

/// A place and its "also" entries: a record's default place, or the place
/// in force for it, whoever placed it (reading 19).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DefaultPlace {
    pub place: Place,
    pub also: Vec<Place>,
}

impl DefaultPlace {
    /// A mode's own place, with no "also" entries.
    pub fn of_mode(mode: Mode) -> DefaultPlace {
        DefaultPlace {
            place: mode_place(mode),
            also: Vec::new(),
        }
    }
}

/// The parts of sections 1 and 2.2 that [`default_place_without`] can
/// leave out (section 2.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TypeRule {
    /// A `text`, `tool-use` or `tool-result` part gives its kind's mode,
    /// whatever media type it declares.
    ByKind,
    /// An exact entry gives its mode.
    MediaExact,
    /// A `<type>/*` entry gives its mode.
    MediaWildcard,
    /// A record with no mode is placed in [`FALLBACK`].
    Fallback,
    /// Open pairs and trios are candidates beside the modes.
    OpenBlend,
    /// The lowest of several candidates holding every mode is chosen.
    LowestBlock,
    /// Else the place is the first mode in block order.
    FirstInBlockOrder,
    /// The other modes are "also" entries.
    AlsoEntries,
}

impl TypeRule {
    /// The eight, in the order of the contract's table.
    pub const ALL: [TypeRule; 8] = [
        TypeRule::ByKind,
        TypeRule::MediaExact,
        TypeRule::MediaWildcard,
        TypeRule::Fallback,
        TypeRule::OpenBlend,
        TypeRule::LowestBlock,
        TypeRule::FirstInBlockOrder,
        TypeRule::AlsoEntries,
    ];

    /// The rule's name, as the vectors and the Ablation table write it.
    pub fn name(self) -> &'static str {
        match self {
            TypeRule::ByKind => "by-kind",
            TypeRule::MediaExact => "media-exact",
            TypeRule::MediaWildcard => "media-wildcard",
            TypeRule::Fallback => "fallback",
            TypeRule::OpenBlend => "open-blend",
            TypeRule::LowestBlock => "lowest-block",
            TypeRule::FirstInBlockOrder => "first-in-block-order",
            TypeRule::AlsoEntries => "also-entries",
        }
    }
}

/// The modes a record's parts give, each once, in the order the parts
/// first give them (section 2.1).
pub fn modes_given(parts: &[Part], types: &TypeList) -> Vec<Mode> {
    modes_with(parts, types, None)
}

fn modes_with(parts: &[Part], types: &TypeList, without: Option<TypeRule>) -> Vec<Mode> {
    let on = |reading| {
        let rule = match reading {
            Reading::ByKind => TypeRule::ByKind,
            Reading::Exact => TypeRule::MediaExact,
            Reading::Wildcard => TypeRule::MediaWildcard,
        };
        without != Some(rule)
    };
    let mut out = Vec::new();
    for mode in parts.iter().filter_map(|p| types.mode_with(p, on)) {
        if !out.contains(&mode) {
            out.push(mode);
        }
    }
    out
}

/// A record's default place (section 2.2): with no mode, [`FALLBACK`];
/// else the lowest open block holding every mode its parts give, the modes
/// always open; else the first of them in block order, with the others as
/// "also" entries in block order. Never a kind.
pub fn default_place(parts: &[Part], open: &Open, types: &TypeList) -> DefaultPlace {
    choose(&modes_with(parts, types, None), open, None)
}

/// [`default_place`] with one type rule left out (section 2.3). `None` only
/// without [`TypeRule::Fallback`], for a record none of whose parts gives a
/// mode (reading 11).
pub fn default_place_without(
    parts: &[Part],
    open: &Open,
    types: &TypeList,
    rule: TypeRule,
) -> Option<DefaultPlace> {
    let given = modes_with(parts, types, Some(rule));
    if given.is_empty() && rule == TypeRule::Fallback {
        return None;
    }
    Some(choose(&given, open, Some(rule)))
}

fn choose(given: &[Mode], open: &Open, without: Option<TypeRule>) -> DefaultPlace {
    let on = |rule| without != Some(rule);
    let Some(&earliest) = given.first() else {
        return DefaultPlace::of_mode(FALLBACK);
    };
    let holding: Vec<Place> = (1..BLOCKS)
        .filter(|&b| Mode::from_block(b).is_some() || on(TypeRule::OpenBlend))
        .filter(|&b| given.iter().all(|m| modes_of(b).contains(m)))
        .filter_map(|b| Category::block(b).and_then(Place::new))
        .filter(|p| open.is_open(p.category()))
        .collect();
    let pick = if on(TypeRule::LowestBlock) {
        holding.iter().min().copied()
    } else {
        // Without the rule, only a sole candidate is chosen (reading 10).
        match holding.as_slice() {
            [only] => Some(*only),
            _ => None,
        }
    };
    if let Some(place) = pick {
        return DefaultPlace {
            place,
            also: Vec::new(),
        };
    }
    let first = if on(TypeRule::FirstInBlockOrder) {
        given.iter().copied().min().unwrap_or(earliest)
    } else {
        earliest
    };
    let mut also: Vec<Mode> = if on(TypeRule::AlsoEntries) {
        given.iter().copied().filter(|&m| m != first).collect()
    } else {
        Vec::new()
    };
    // Mode's order is block order.
    also.sort();
    DefaultPlace {
        place: mode_place(first),
        also: also.into_iter().map(mode_place).collect(),
    }
}

/// A mode's block as a place. Every mode's block is one: the arm that
/// says otherwise cannot run.
fn mode_place(mode: Mode) -> Place {
    match Category::block(mode.block()).and_then(Place::new) {
        Some(place) => place,
        None => unreachable!("block {} is a mode's, so a place", mode.block()),
    }
}
