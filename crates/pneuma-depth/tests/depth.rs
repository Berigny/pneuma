//! Shared depth against `shared-depth.json`, and its properties.

// Reads the vector file from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::PathBuf;

use pneuma_depth::{shared_depth, shared_depth_by_z, times_29_divides, Path, PATHS};
use pneuma_lattice::Place;
use proptest::prelude::*;
use serde_json::Value;

fn vectors() -> Value {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spikes/vectors/shared-depth.json");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

/// A path from a JSON array, if it is three integers that make a valid path.
fn path_of(v: &Value) -> Option<Path> {
    match v.as_array()?.as_slice() {
        [a, b, c] => Path::new(a.as_i64()?, b.as_i64()?, c.as_i64()?),
        _ => None,
    }
}

fn json_of(p: Path) -> Value {
    serde_json::json!(p.slots())
}

#[test]
fn paths_count_order_and_z() {
    let v = vectors();
    let paths = Path::all();
    assert_eq!(paths.len(), PATHS);
    assert_eq!(v["count"], PATHS);
    for (len, n) in [(1, 26), (2, 676), (3, 17_576)] {
        assert_eq!(paths.iter().filter(|p| p.length() == len).count(), n);
        assert_eq!(v["by_length"][len.to_string()], n);
    }
    let first: Vec<Value> = paths[..4].iter().map(|&p| json_of(p)).collect();
    assert_eq!(Value::Array(first), v["first"]);
    assert_eq!(json_of(paths[PATHS - 1]), v["last"]);
    let mut sorted = paths.clone();
    sorted.sort();
    assert_eq!(sorted, paths, "path order is the derived order");
    // z is distinct for every valid path, from 1 to 22,646.
    let zs: BTreeSet<u32> = paths.iter().map(|p| p.z()).collect();
    assert_eq!(zs.len(), PATHS);
    assert_eq!((zs.first(), zs.last()), (Some(&1), Some(&22_646)));
    // Each x1 owns 703 consecutive paths.
    assert!(paths
        .chunks(703)
        .enumerate()
        .all(|(i, c)| c.iter().all(|p| p.slots()[0] as usize == i + 1)));
}

#[test]
fn validity() {
    let v = vectors();
    let cases = v["validity"].as_array().unwrap();
    assert_eq!(cases.len(), 16);
    for case in cases {
        assert_eq!(
            path_of(&case["path"]).is_some(),
            case["valid"].as_bool().unwrap(),
            "{}",
            case["path"]
        );
    }
    // A place's path.
    assert_eq!(
        Path::of_place(Place::parse("b12-s3").unwrap()),
        Path::new(12, 3, 0).unwrap()
    );
    assert_eq!(
        Path::of_place(Place::parse("b26-s26-s26").unwrap()),
        Path::new(26, 26, 26).unwrap()
    );
}

#[test]
fn sample_pairs_both_ways() {
    let v = vectors();
    let pairs = v["pairs"].as_array().unwrap();
    assert_eq!(pairs.len(), 377);
    for p in pairs {
        let (a, b) = (path_of(&p["a"]).unwrap(), path_of(&p["b"]).unwrap());
        assert_eq!(p["z_a"], a.z());
        assert_eq!(p["z_b"], b.z());
        let depth = p["depth"].as_u64().unwrap() as u8;
        assert_eq!(shared_depth(a, b), depth, "{a:?} {b:?}");
        assert_eq!(shared_depth_by_z(a, b), depth, "{a:?} {b:?}");
        assert_eq!(shared_depth(b, a), depth);
    }
    // Boundary cases: a path against its parent, its sibling and its kind;
    // the first against the last.
    let p = |a, b, c| Path::new(a, b, c).unwrap();
    assert_eq!(shared_depth(p(12, 3, 0), p(12, 0, 0)), 1);
    assert_eq!(shared_depth(p(12, 3, 0), p(12, 4, 0)), 1);
    assert_eq!(shared_depth(p(12, 3, 0), p(12, 3, 5)), 2);
    assert_eq!(shared_depth(p(1, 0, 0), p(26, 26, 26)), 0);
    // Two records at the same pair share depth 1 and no kind.
    assert_eq!(shared_depth(p(12, 0, 0), p(12, 0, 0)), 1);
}

#[test]
fn powers_of_29() {
    assert_eq!(times_29_divides(1), 0);
    assert_eq!(times_29_divides(29), 1);
    assert_eq!(times_29_divides(-29 * 29), 2);
    assert_eq!(times_29_divides(29 * 29 * 29 * 7), 3);
    assert!(std::panic::catch_unwind(|| times_29_divides(0)).is_err());
}

fn path() -> impl Strategy<Value = Path> {
    (1i64..=26, 0i64..=26, 0i64..=26)
        .prop_map(|(a, b, c)| Path::new(a, b, if b == 0 { 0 } else { c }).unwrap())
}

proptest! {
    #[test]
    fn both_ways_agree_and_are_symmetric(a in path(), b in path()) {
        let d = shared_depth(a, b);
        prop_assert_eq!(shared_depth_by_z(a, b), d);
        prop_assert_eq!(shared_depth(b, a), d);
        prop_assert!(d <= a.length().min(b.length()));
        prop_assert_eq!(a == b, a.z() == b.z());
        if a != b {
            prop_assert!(d < 3);
        }
    }

    #[test]
    fn out_of_range_slots_are_invalid(a in -5i64..40, b in -5i64..40, c in -5i64..40) {
        let valid = (1..=26).contains(&a) && (0..=26).contains(&b) && (0..=26).contains(&c) && !(b == 0 && c != 0);
        prop_assert_eq!(Path::new(a, b, c).is_some(), valid);
    }
}
