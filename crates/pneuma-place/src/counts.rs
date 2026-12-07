//! Evidencing a mode, and the unmet pair and uncovered counts (contract
//! sections 3 and 4).

use std::collections::BTreeSet;

use pneuma_lattice::{block_kind, modes_of, BlockKind, Category, Mode, Place, BLOCKS, SLOTS};
use pneuma_walks::Open;

use crate::place::DefaultPlace;

/// The modes of a place's top block: a kind's are its top block's
/// (reading 14).
fn place_modes(place: Place) -> &'static [Mode] {
    modes_of(place.category().top_block())
}

/// The record evidences `m`: it is one of the place's modes or of an
/// "also" entry's (section 3).
pub fn evidences(p: &DefaultPlace, m: Mode) -> bool {
    std::iter::once(&p.place)
        .chain(&p.also)
        .any(|&q| place_modes(q).contains(&m))
}

/// The parts of section 4 that the counts' seams can leave out
/// (section 4.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CountRule {
    /// An "also" mode opposite one of the place's modes is left out.
    OppositeLeftOut,
    /// Modes no pair or trio can hold are never unmet.
    HeldBySomeBlend,
    /// An open pair or trio holding the modes meets them.
    OpenBlendMeets,
    /// An unmet record is uncovered.
    UnmetIsUncovered,
    /// A record at a category with an open kind is uncovered.
    UnfitKinds,
}

impl CountRule {
    /// The five, in the order of the contract's table.
    pub const ALL: [CountRule; 5] = [
        CountRule::OppositeLeftOut,
        CountRule::HeldBySomeBlend,
        CountRule::OpenBlendMeets,
        CountRule::UnmetIsUncovered,
        CountRule::UnfitKinds,
    ];

    /// The rule's name, as the vectors and the Ablation table write it.
    pub fn name(self) -> &'static str {
        match self {
            CountRule::OppositeLeftOut => "opposite-left-out",
            CountRule::HeldBySomeBlend => "held-by-some-blend",
            CountRule::OpenBlendMeets => "open-blend-meets",
            CountRule::UnmetIsUncovered => "unmet-is-uncovered",
            CountRule::UnfitKinds => "unfit-kinds",
        }
    }
}

/// The record's modes for the counts (section 4.1): the place's, and each
/// "also" entry's but those opposite one of the place's.
fn counted_modes(p: &DefaultPlace, without: Option<CountRule>) -> BTreeSet<Mode> {
    let own = place_modes(p.place);
    let mut modes: BTreeSet<Mode> = own.iter().copied().collect();
    for &m in p.also.iter().flat_map(|&a| place_modes(a)) {
        if without == Some(CountRule::OppositeLeftOut) || !own.contains(&m.opposite()) {
            modes.insert(m);
        }
    }
    modes
}

/// The record is unmet (section 4.2): its modes reach past its place's,
/// some pair or trio holds them all, and none that does is open.
pub fn is_unmet(p: &DefaultPlace, open: &Open) -> bool {
    unmet_with(p, open, None)
}

/// [`is_unmet`] with one count rule left out.
pub fn is_unmet_without(p: &DefaultPlace, open: &Open, rule: CountRule) -> bool {
    unmet_with(p, open, Some(rule))
}

fn unmet_with(p: &DefaultPlace, open: &Open, without: Option<CountRule>) -> bool {
    let on = |rule| without != Some(rule);
    let modes = counted_modes(p, without);
    if modes.len() == place_modes(p.place).len() {
        return false;
    }
    let mut holding = (1..BLOCKS)
        .filter(|&b| matches!(block_kind(b), Some(BlockKind::Pair | BlockKind::Trio)))
        .filter(|&b| modes.iter().all(|m| modes_of(b).contains(m)))
        .filter_map(Category::block)
        .peekable();
    if on(CountRule::HeldBySomeBlend) && holding.peek().is_none() {
        return false;
    }
    !(on(CountRule::OpenBlendMeets) && holding.any(|c| open.is_open(c)))
}

/// The record is uncovered (section 4.3): its place has an open kind one
/// slot below it, or it is unmet. It counts once.
pub fn is_uncovered(p: &DefaultPlace, open: &Open) -> bool {
    uncovered_with(p, open, None)
}

/// [`is_uncovered`] with one count rule left out.
pub fn is_uncovered_without(p: &DefaultPlace, open: &Open, rule: CountRule) -> bool {
    uncovered_with(p, open, Some(rule))
}

fn uncovered_with(p: &DefaultPlace, open: &Open, without: Option<CountRule>) -> bool {
    let on = |rule| without != Some(rule);
    let place = p.place.category();
    let unfit = (1..=SLOTS)
        .filter_map(|s| place.kind(s))
        .any(|k| open.is_open(k));
    (on(CountRule::UnfitKinds) && unfit)
        || (on(CountRule::UnmetIsUncovered) && unmet_with(p, open, without))
}

/// How many of the places in force are unmet (section 4.4).
pub fn unmet_pairs(places: &[DefaultPlace], open: &Open) -> u64 {
    places
        .iter()
        .map(|p| u64::from(unmet_with(p, open, None)))
        .sum()
}

/// [`unmet_pairs`] with one count rule left out.
pub fn unmet_pairs_without(places: &[DefaultPlace], open: &Open, rule: CountRule) -> u64 {
    places
        .iter()
        .map(|p| u64::from(unmet_with(p, open, Some(rule))))
        .sum()
}

/// How many of the places in force are uncovered (section 4.4).
pub fn uncovered(places: &[DefaultPlace], open: &Open) -> u64 {
    places
        .iter()
        .map(|p| u64::from(uncovered_with(p, open, None)))
        .sum()
}

/// [`uncovered`] with one count rule left out.
pub fn uncovered_without(places: &[DefaultPlace], open: &Open, rule: CountRule) -> u64 {
    places
        .iter()
        .map(|p| u64::from(uncovered_with(p, open, Some(rule))))
        .sum()
}
