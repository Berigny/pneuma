//! T14 (spec section 4): shared depth over every ordered pair of the 18,278
//! valid paths, 334,085,284 pairs, built two ways and hashed.
//!
//! Each pair's depth by leading slots must equal its depth by the powers of
//! 29 dividing z_a − z_b, and depth(a, b) must equal depth(b, a). The depths,
//! one byte per pair with rows a and columns b in path order, hash to the
//! SHA-256 in `shared-depth.json`.
//!
//! It runs in release (`cargo test --release`, as CI does), where it takes
//! about 2 seconds. An unoptimised build takes over a minute, so a debug
//! run skips it; `cargo test -- --include-ignored` runs it there anyway.
//!
//! T16 (spec section 4.1): a path's number over every pair of a place with
//! an empty slot, 702 of them, and a path, 12,831,156 pairs. The path's
//! number lies in the place's range exactly when, slot by slot, the path is
//! the place or under it. It runs in every build.

// Reads the vector file from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::PathBuf;

use pneuma_depth::{shared_depth, shared_depth_by_z, Path, PATHS};
use serde_json::Value;
use sha2::{Digest, Sha256};

fn vectors() -> Value {
    let vectors =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spikes/vectors/shared-depth.json");
    serde_json::from_slice(&std::fs::read(vectors).unwrap()).unwrap()
}

/// Whether `path` is `place` or under it, slot by slot: its leading slots
/// are the place's present ones. It reads the slots and nothing else.
fn under_by_slots(place: Path, path: Path) -> bool {
    let n = usize::from(place.length());
    path.slots()[..n] == place.slots()[..n]
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "over a minute unoptimised; runs under cargo test --release"
)]
fn t14_every_ordered_pair_of_the_valid_paths() {
    let want = vectors();
    let table = &want["table"];

    let paths = Path::all();
    assert_eq!(paths.len(), PATHS);
    let mut hash = Sha256::new();
    let mut identical = [0u64; 4];
    let mut different = [0u64; 4];
    let mut row = vec![0u8; PATHS];
    for &a in &paths {
        for (cell, &b) in row.iter_mut().zip(&paths) {
            let depth = shared_depth(a, b);
            if a == b {
                identical[usize::from(depth)] += 1;
            } else {
                assert_eq!(shared_depth_by_z(a, b), depth, "{a:?} {b:?}");
                different[usize::from(depth)] += 1;
            }
            assert_eq!(shared_depth(b, a), depth, "symmetry {a:?} {b:?}");
            *cell = depth;
        }
        hash.update(&row);
    }
    let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(digest, table["sha256"].as_str().unwrap());
    assert_eq!(
        digest,
        "464ba3f00e8656f2d09bf94dacaa54b8d915a89dd56cf143d47ccc354f228085"
    );
    assert_eq!(different, [321_235_850, 12_356_604, 474_552, 0]);
    assert_eq!(identical, [0, 26, 676, 17_576]);
    for (i, n) in different.iter().enumerate() {
        assert_eq!(table["different_pairs_by_depth"][i.to_string()], *n);
    }
    for (i, n) in identical.iter().enumerate().skip(1) {
        assert_eq!(table["identical_pairs_by_depth"][i.to_string()], *n);
    }
    assert_eq!(different.iter().chain(&identical).sum::<u64>(), 334_085_284);
}

#[test]
fn t16_every_place_with_an_empty_slot_against_every_path() {
    let want = vectors();
    let want = &want["path_number"]["every_pair"];

    let paths = Path::all();
    let numbers: Vec<u16> = paths.iter().map(|p| p.number()).collect();
    let (mut places, mut pairs, mut under) = (0u64, 0u64, 0u64);
    for &place in paths.iter().filter(|p| p.length() < 3) {
        let range = place.range();
        assert_eq!(*range.start(), place.number());
        places += 1;
        for (&path, n) in paths.iter().zip(&numbers) {
            let by_slots = under_by_slots(place, path);
            if range.contains(n) != by_slots {
                panic!("{place:?} {range:?} against {path:?} {n}: by slots {by_slots}");
            }
            pairs += 1;
            under += u64::from(by_slots);
        }
    }
    assert_eq!((places, pairs, under), (702, 12_831_156, 36_530));
    assert_eq!(pairs, 702 * PATHS as u64);
    // A block holds itself and 702 places under it; a kind, itself and 26.
    assert_eq!(under, 26 * 703 + 26 * 26 * 27);
    assert_eq!(want["places"], places);
    assert_eq!(want["paths"], PATHS);
    assert_eq!(want["pairs"], pairs);
    assert_eq!(want["under"], under);

    // A place with no empty slot has nothing under it: its range is its
    // own number, which no other path has.
    for &place in paths.iter().filter(|p| p.length() == 3) {
        assert_eq!(place.range(), place.number()..=place.number());
    }
}

#[test]
fn t16_numbers_are_distinct_and_in_path_order() {
    let want = vectors();
    let want = &want["path_number"];

    let paths = Path::all();
    let numbers: Vec<u16> = paths.iter().map(|p| p.number()).collect();
    // Distinct for every path.
    let distinct: BTreeSet<u16> = numbers.iter().copied().collect();
    assert_eq!(distinct.len(), PATHS);
    // In path order, which is the slots in dictionary order: each number is
    // above the one before it.
    assert!(numbers.windows(2).all(|w| w[0] < w[1]));
    let mut by_number = paths.clone();
    by_number.sort_by_key(|p| p.number());
    assert_eq!(by_number, paths);
    assert_eq!((numbers[0], numbers[PATHS - 1]), (841, 22_646));
    assert_eq!(want["first"], numbers[0]);
    assert_eq!(want["last"], numbers[PATHS - 1]);
    // Every range ends below 2^16: the highest is block 26's.
    let top = paths.iter().map(|p| *p.range().end()).max();
    assert_eq!(top, Some(22_706));

    // z has the same slots with the weights turned round, so the two are
    // equal only where the first and last slots are.
    for &p in &paths {
        let [x1, x2, x3] = p.slots().map(u32::from);
        assert_eq!(u32::from(p.number()), 841 * x1 + 29 * x2 + x3);
        assert_eq!(p.z(), x1 + 29 * x2 + 841 * x3, "z is as it was");
        assert_eq!(u32::from(p.number()) == p.z(), x1 == x3, "{p:?}");
    }

    // The numbers in path order, two bytes each, high byte first.
    let mut hash = Sha256::new();
    for n in &numbers {
        hash.update(n.to_be_bytes());
    }
    let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(digest, want["sha256"].as_str().unwrap());
    assert_eq!(
        digest,
        "133254108ebc688654d895642ee42240f4d3677e4a58c351027ac3acbeb3d95c"
    );
}

#[test]
fn t16_number_and_range_vectors() {
    let want = vectors();
    let cases = want["path_number"]["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 12);
    for case in cases {
        let slots: Vec<i64> = case["path"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_i64().unwrap())
            .collect();
        let path = Path::new(slots[0], slots[1], slots[2]).unwrap();
        assert_eq!(case["number"], path.number(), "{path:?}");
        let range = path.range();
        assert_eq!(
            case["range"],
            serde_json::json!([range.start(), range.end()]),
            "{path:?}"
        );
    }

    // The third audit's vectors, as E55-T01 states them.
    let p = |a, b, c| Path::new(a, b, c).unwrap();
    assert_eq!(p(1, 0, 0).number(), 841);
    assert_eq!(p(1, 0, 0).range(), 841..=1681);
    assert_eq!(p(1, 3, 0).number(), 928);
    assert_eq!(p(1, 3, 0).range(), 928..=956);
    assert_eq!(p(1, 3, 7).number(), 935);
    assert_eq!(p(1, 3, 7).range(), 935..=935);
    assert_eq!(p(12, 0, 0).number(), 10_092);
    assert_eq!(p(12, 0, 0).range(), 10_092..=10_932);
    assert_eq!(p(12, 5, 0).number(), 10_237);
    assert_eq!(p(12, 5, 0).range(), 10_237..=10_265);
    assert_eq!(p(26, 26, 26).number(), 22_646);
    // The last path under a block is short of the end of the block's
    // range, and the next block begins just after it.
    assert_eq!(p(1, 26, 26).number(), 1621);
    assert_eq!(p(2, 0, 0).number(), 1682);
}
