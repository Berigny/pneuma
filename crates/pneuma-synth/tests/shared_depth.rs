//! The two shared-depth functions agree on every pair of paths (decide
//! contract, section 7.2). `pneuma_decide::shared_depth` is the links
//! builder's own, and its result writes the fact `shared_kind`;
//! `pneuma_depth::shared_depth` is the one T14 checks over every pair
//! (`crates/pneuma-depth/tests/all_pairs.rs`). Here both are asked for the
//! depth of every ordered pair of the 18,278 paths, a path with itself
//! included, 334,085,284 pairs, and must give the same number. The core,
//! block 0, is left out: it is no path of `pneuma-depth`'s, and the builder
//! never measures it, since a place is never the core (section 2.1).
//!
//! The paths are listed here, slot by slot, and each is handed to the two
//! crates as their own types and read back; neither function, and no list
//! either crate makes, builds them. The test counts the paths it listed
//! and the pairs it compared, so it cannot pass by comparing none.
//!
//! It runs in release (`cargo test --release`, as CI does), where it takes
//! about 2 seconds. An unoptimised build takes about half a minute, so a
//! debug run skips it, as it skips T14; `cargo test -- --include-ignored`
//! runs it there anyway.

use pneuma_depth::Path;
use pneuma_lattice::Category;

/// A path's block, and each kind slot under it, is 1 to 26.
const SLOTS: u8 = 26;

/// Every path's slots, in path order: a block, then no kind slot, one or
/// two.
fn every_path() -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for block in 1..=SLOTS {
        out.push(vec![block]);
        for first in 1..=SLOTS {
            out.push(vec![block, first]);
            for second in 1..=SLOTS {
                out.push(vec![block, first, second]);
            }
        }
    }
    out
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "about half a minute unoptimised; runs under cargo test --release"
)]
fn both_shared_depths_agree_on_every_ordered_pair_of_paths() {
    let listed = every_path();
    // 26 blocks, 26² kinds one slot down and 26³ two slots down, each once.
    assert_eq!(listed.len(), 18_278);
    assert!(listed.windows(2).all(|w| w[0] < w[1]));

    // Each path as the two crates hold it, read back slot for slot.
    let paths: Vec<(Category, Path)> = listed
        .iter()
        .map(|slots| {
            let mut three = [0u8; 3];
            three[..slots.len()].copy_from_slice(slots);
            let category = Category::from_slots(slots).unwrap();
            let [x1, x2, x3] = three.map(i64::from);
            let path = Path::new(x1, x2, x3).unwrap();
            assert_eq!(category.slots(), slots.as_slice());
            assert_eq!(path.slots(), three);
            (category, path)
        })
        .collect();

    let mut pairs = 0u64;
    for &(category_a, path_a) in &paths {
        for &(category_b, path_b) in &paths {
            let by_links = pneuma_decide::shared_depth(category_a, category_b);
            let by_depth = usize::from(pneuma_depth::shared_depth(path_a, path_b));
            assert_eq!(by_links, by_depth, "{category_a} and {category_b}");
            pairs += 1;
        }
    }
    assert_eq!(pairs, 334_085_284);
}
