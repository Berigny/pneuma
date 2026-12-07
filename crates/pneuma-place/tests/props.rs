//! Section 5's properties (docs/contracts/place.md) with `proptest`:
//!
//! - the default place never depends on the order of the parts, and an
//!   accepted type list never on the order of its entries;
//! - a default evidences every mode its parts give, its place is open, and
//!   its "also" entries are other modes, in block order, once each;
//! - under `Open::none()`, a default is a mode;
//! - a default whose modes hold no two opposite ones is unmet exactly when
//!   it has two or more modes and its place is a mode;
//! - adding an "also" mode opposite one of the place's modes never changes
//!   whether a record is unmet;
//! - an unmet record is uncovered;
//! - the totals never depend on the order of the records.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;

use pneuma_place::{
    default_place, evidences, is_uncovered, is_unmet, modes_given, uncovered, unmet_pairs,
    Category, DefaultPlace, Mode, Open, Part, PartKind, Place, TypeList,
};
use proptest::prelude::*;

/// The draft list, with exact entries for Motion and Measurements as the
/// vectors' synthetic list has.
fn types() -> TypeList {
    let lists: BTreeMap<Mode, Vec<&str>> = [
        (Mode::Text, vec!["text"]),
        (Mode::Images, vec!["image/*"]),
        (Mode::Sound, vec!["audio/*"]),
        (Mode::Motion, vec!["application/gpx+xml"]),
        (Mode::Measurements, vec!["text/csv"]),
        (Mode::Actions, vec!["tool-use", "tool-result"]),
    ]
    .into();
    TypeList::new(&lists).unwrap()
}

const MEDIA: [&str; 9] = [
    "image/png",
    "IMAGE/JPEG; q=1",
    "audio/ogg",
    "application/gpx+xml",
    "text/csv",
    "application/pdf",
    "image",
    "",
    "image/png\t",
];

fn part() -> impl Strategy<Value = Part> {
    (
        proptest::sample::select(PartKind::ALL.to_vec()),
        proptest::option::of(proptest::sample::select(MEDIA.to_vec())),
    )
        .prop_map(|(kind, media)| Part {
            kind,
            media_type: media.map(str::to_string),
        })
}

/// An open set of pairs, trios and a few kinds.
fn open() -> impl Strategy<Value = Open> {
    proptest::collection::btree_set(
        prop_oneof![
            (7u8..27).prop_map(|b| vec![b]),
            ((1u8..27), (1u8..27)).prop_map(|(b, s)| vec![b, s]),
        ],
        0..10,
    )
    .prop_map(|set| Open::new(set.iter().filter_map(|s| Category::from_slots(s))))
}

fn place() -> impl Strategy<Value = Place> {
    prop_oneof![
        (1u8..27).prop_map(|b| vec![b]),
        ((1u8..27), (1u8..27)).prop_map(|(b, s)| vec![b, s]),
        ((1u8..27), (1u8..27), (1u8..27)).prop_map(|(b, s, t)| vec![b, s, t]),
    ]
    .prop_map(|slots| Place::new(Category::from_slots(&slots).unwrap()).unwrap())
}

fn placed() -> impl Strategy<Value = DefaultPlace> {
    (place(), proptest::collection::vec(place(), 0..4))
        .prop_map(|(place, also)| DefaultPlace { place, also })
}

fn mode_of(p: Place) -> Option<Mode> {
    let c = p.category();
    if c.depth() == 1 {
        Mode::from_block(c.top_block())
    } else {
        None
    }
}

fn mode_place(m: Mode) -> Place {
    Place::new(Category::block(m.block()).unwrap()).unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn the_default_never_depends_on_part_order(
        parts in proptest::collection::vec(part(), 0..7),
        open in open(),
        seed in any::<u64>(),
    ) {
        let types = types();
        let base = default_place(&parts, &open, &types);
        let mut shuffled = parts.clone();
        // A seeded Fisher-Yates shuffle, and the reverse.
        let mut s = seed;
        for i in (1..shuffled.len()).rev() {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let j = usize::try_from(s >> 33).unwrap() % (i + 1);
            shuffled.swap(i, j);
        }
        prop_assert_eq!(default_place(&shuffled, &open, &types), base.clone());
        shuffled.reverse();
        prop_assert_eq!(default_place(&shuffled, &open, &types), base);
    }

    #[test]
    fn an_accepted_lists_order_changes_nothing(seed in any::<u64>()) {
        // The place set keeps an enum list's values without order
        // (reading 9).
        let mut lists: BTreeMap<Mode, Vec<&str>> = [
            (Mode::Text, vec!["text", "text/plain"]),
            (Mode::Images, vec!["image/*", "application/pdf"]),
            (Mode::Sound, vec!["audio/*"]),
            (Mode::Actions, vec!["tool-use", "tool-result", "application/json"]),
        ]
        .into();
        let base = TypeList::new(&lists).unwrap();
        let mut s = seed;
        for entries in lists.values_mut() {
            for i in (1..entries.len()).rev() {
                s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let j = usize::try_from(s >> 33).unwrap() % (i + 1);
                entries.swap(i, j);
            }
        }
        prop_assert_eq!(TypeList::new(&lists).unwrap(), base);
    }

    #[test]
    fn a_default_evidences_its_modes_and_is_open(
        parts in proptest::collection::vec(part(), 0..7),
        open in open(),
    ) {
        let types = types();
        let d = default_place(&parts, &open, &types);
        for m in modes_given(&parts, &types) {
            prop_assert!(evidences(&d, m), "{:?}", m);
        }
        prop_assert!(open.is_open(d.place.category()));
        prop_assert_eq!(d.place.category().depth(), 1);
        let also: Vec<Mode> = d.also.iter().map(|&a| mode_of(a).unwrap()).collect();
        let mut sorted = also.clone();
        sorted.sort();
        sorted.dedup();
        prop_assert_eq!(&also, &sorted);
        prop_assert!(!d.also.contains(&d.place));
        if !d.also.is_empty() {
            prop_assert!(mode_of(d.place).is_some());
        }
    }

    #[test]
    fn under_open_none_a_default_is_a_mode(parts in proptest::collection::vec(part(), 0..7)) {
        let types = types();
        let d = default_place(&parts, &Open::none(), &types);
        prop_assert!(mode_of(d.place).is_some());
        let given = modes_given(&parts, &types);
        if !given.is_empty() {
            prop_assert_eq!(d.place, mode_place(*given.iter().min().unwrap()));
            prop_assert_eq!(d.also.len() + 1, given.len());
        }
    }

    #[test]
    fn a_default_is_unmet_when_it_falls_back_for_holdable_modes(
        parts in proptest::collection::vec(part(), 0..7),
        open in open(),
    ) {
        let types = types();
        let given = modes_given(&parts, &types);
        prop_assume!(!given.is_empty());
        prop_assume!(given.iter().all(|m| !given.contains(&m.opposite())));
        let d = default_place(&parts, &open, &types);
        let want = given.len() >= 2 && mode_of(d.place).is_some();
        prop_assert_eq!(is_unmet(&d, &open), want);
    }

    #[test]
    fn an_opposite_also_mode_never_changes_unmet(p in placed(), open in open(), pick in any::<usize>()) {
        let own = pneuma_lattice::modes_of(p.place.category().top_block());
        let opposite = own[pick % own.len()].opposite();
        let mut q = p.clone();
        q.also.push(mode_place(opposite));
        prop_assert_eq!(is_unmet(&q, &open), is_unmet(&p, &open));
    }

    #[test]
    fn an_unmet_record_is_uncovered(p in placed(), open in open()) {
        prop_assert!(!is_unmet(&p, &open) || is_uncovered(&p, &open));
    }

    #[test]
    fn the_totals_never_depend_on_record_order(
        places in proptest::collection::vec(placed(), 0..8),
        open in open(),
    ) {
        let mut reversed = places.clone();
        reversed.reverse();
        prop_assert_eq!(unmet_pairs(&reversed, &open), unmet_pairs(&places, &open));
        prop_assert_eq!(uncovered(&reversed, &open), uncovered(&places, &open));
        let flags = places.iter().filter(|p| is_unmet(p, &open)).count();
        prop_assert_eq!(unmet_pairs(&places, &open), u64::try_from(flags).unwrap());
    }
}
