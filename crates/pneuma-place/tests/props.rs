//! Section 6's properties (docs/contracts/place.md) with `proptest`:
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
//! - the totals never depend on the order of the records;
//! - the bands never depend on the order of the siblings, and neither does
//!   a refusal;
//! - the bands come in the table's order, then sibling order, once each;
//!   "same as" and "refinement of" never name one sibling, nor stand beside
//!   "exclusive";
//! - "same as" is mutual;
//! - an empty candidate holds no band.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;

use pneuma_place::{
    bands, default_place, evidences, is_uncovered, is_unmet, modes_given, uncovered, unmet_pairs,
    Band, Category, Cover, DefaultPlace, Mode, Open, Part, PartKind, Place, TypeList,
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
// A test builds open sets other than Open::none() (section 7).
#[allow(clippy::disallowed_methods)]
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

/// A count: mostly small, so the boundaries are reached, sometimes any u64.
fn count() -> BoxedStrategy<u64> {
    prop_oneof![4 => 0u64..60, 1 => any::<u64>()].boxed()
}

/// A candidate's count and covers that sets can have: no cover shares more
/// than it holds or than C holds.
fn band_input() -> impl Strategy<Value = (u64, Cover, Vec<Cover>)> {
    count().prop_flat_map(|c| {
        let cover = count().prop_flat_map(move |size| {
            (0..=size.min(c)).prop_map(move |shared_with_c| Cover {
                size,
                shared_with_c,
            })
        });
        (
            Just(c),
            cover.clone(),
            proptest::collection::vec(cover, 0..7),
        )
    })
}

/// Any covers, most of them counts no sets can have.
fn any_band_input() -> impl Strategy<Value = (u64, Cover, Vec<Cover>)> {
    let cover = (0u64..12, 0u64..12).prop_map(|(size, shared_with_c)| Cover {
        size,
        shared_with_c,
    });
    (
        0u64..12,
        cover.clone(),
        proptest::collection::vec(cover, 0..7),
    )
}

/// A seeded shuffle's order: order[j] is the index, in the list given, of
/// the item now at j.
fn shuffled_order(len: usize, seed: u64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..len).collect();
    let mut s = seed;
    for i in (1..len).rev() {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let j = usize::try_from(s >> 33).unwrap() % (i + 1);
        order.swap(i, j);
    }
    order
}

/// Bands read for the siblings in `order`, each index moved with its
/// sibling, in the result's order.
fn moved(result: &[Band], order: &[usize]) -> Vec<Band> {
    let at = |i: usize| order.iter().position(|&o| o == i).unwrap();
    let mut out: Vec<Band> = result
        .iter()
        .map(|&b| match b {
            Band::SameAs(i) => Band::SameAs(at(i)),
            Band::RefinementOf(i) => Band::RefinementOf(at(i)),
            other => other,
        })
        .collect();
    out.sort();
    out
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn bands_never_depend_on_sibling_order(
        (c, parent, siblings) in band_input(),
        seed in any::<u64>(),
    ) {
        let base = bands(c, parent, &siblings).unwrap();
        let order = shuffled_order(siblings.len(), seed);
        let shuffled: Vec<Cover> = order.iter().map(|&i| siblings[i]).collect();
        prop_assert_eq!(bands(c, parent, &shuffled).unwrap(), moved(&base, &order));
        let reversed: Vec<Cover> = siblings.iter().rev().copied().collect();
        let back: Vec<usize> = (0..siblings.len()).rev().collect();
        prop_assert_eq!(bands(c, parent, &reversed).unwrap(), moved(&base, &back));
    }

    #[test]
    fn a_refusal_never_depends_on_sibling_order(
        (c, parent, siblings) in any_band_input(),
        seed in any::<u64>(),
    ) {
        let base = bands(c, parent, &siblings);
        let order = shuffled_order(siblings.len(), seed);
        let shuffled: Vec<Cover> = order.iter().map(|&i| siblings[i]).collect();
        let got = bands(c, parent, &shuffled);
        match base {
            Err(e) => prop_assert_eq!(got, Err(e)),
            Ok(b) => prop_assert_eq!(got, Ok(moved(&b, &order))),
        }
    }

    #[test]
    fn bands_come_in_order_once_each((c, parent, siblings) in band_input()) {
        let got = bands(c, parent, &siblings).unwrap();
        prop_assert!(got.windows(2).all(|w| w[0] < w[1]), "{:?}", got);
        let named: Vec<usize> = got.iter().filter_map(|b| b.sibling()).collect();
        let mut distinct = named.clone();
        distinct.dedup();
        prop_assert_eq!(&named.len(), &distinct.len(), "{:?}", got);
        prop_assert!(named.iter().all(|&i| i < siblings.len()));
        prop_assert!(named.is_empty() || !got.contains(&Band::Exclusive), "{:?}", got);
        if c == 0 {
            prop_assert!(got.is_empty(), "{:?}", got);
        }
    }

    #[test]
    fn same_as_is_mutual((c, parent, siblings) in band_input()) {
        let got = bands(c, parent, &siblings).unwrap();
        for (i, x) in siblings.iter().enumerate() {
            let back = Cover { size: c, shared_with_c: x.shared_with_c };
            let mirror = bands(x.size, Cover { size: 1, shared_with_c: 0 }, &[back]).unwrap();
            prop_assert_eq!(
                got.contains(&Band::SameAs(i)),
                mirror.contains(&Band::SameAs(0)),
                "{} beside {:?}", c, x
            );
        }
    }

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
        seed in any::<u64>(),
    ) {
        let order = shuffled_order(places.len(), seed);
        let shuffled: Vec<DefaultPlace> = order.iter().map(|&i| places[i].clone()).collect();
        prop_assert_eq!(unmet_pairs(&shuffled, &open), unmet_pairs(&places, &open));
        prop_assert_eq!(uncovered(&shuffled, &open), uncovered(&places, &open));
        let mut reversed = places.clone();
        reversed.reverse();
        prop_assert_eq!(unmet_pairs(&reversed, &open), unmet_pairs(&places, &open));
        prop_assert_eq!(uncovered(&reversed, &open), uncovered(&places, &open));
        let flags = places.iter().filter(|p| is_unmet(p, &open)).count();
        prop_assert_eq!(unmet_pairs(&places, &open), u64::try_from(flags).unwrap());
    }
}
