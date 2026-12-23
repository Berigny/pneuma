//! Shared depth against `shared-depth.json`, and its properties.
//!
//! T17 (spec section 4.2): the steps between two paths, against the
//! vectors; as a distance on every pair of one block's 703 paths; counted
//! where shared depth ties; and the four-point rule of a tree on sampled
//! sets of four paths, drawn with a fixed seed.

// Reads the vector file from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::PathBuf;

use pneuma_depth::{shared_depth, shared_depth_by_z, steps, times_29_divides, Path, PATHS};
use pneuma_lattice::Place;
use proptest::prelude::*;
use serde_json::Value;
use sha2::{Digest, Sha256};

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

/// Whether the place at `p`'s first `n` slots is on `q`'s way up too: `q`
/// has that many slots, and they are the same.
fn on_the_way_up(p: Path, n: usize, q: Path) -> bool {
    n <= usize::from(q.length()) && p.slots()[..n] == q.slots()[..n]
}

/// The steps between two paths, counted without `steps` or `shared_depth`:
/// the places on one path's way up, itself included, that are not on the
/// other's.
fn steps_by_places(a: Path, b: Path) -> u8 {
    let not_on = |p: Path, q: Path| {
        (1..=usize::from(p.length()))
            .filter(|&n| !on_the_way_up(p, n, q))
            .count()
    };
    (not_on(a, b) + not_on(b, a)) as u8
}

/// One block's 703 paths, in path order.
fn block(x1: u8) -> Vec<Path> {
    let paths: Vec<Path> = Path::all()
        .into_iter()
        .filter(|p| p.slots()[0] == x1)
        .collect();
    assert_eq!(paths.len(), 703);
    paths
}

/// The steps between every ordered pair of `paths`, row by row.
fn steps_table(paths: &[Path]) -> Vec<u8> {
    let mut table = Vec::with_capacity(paths.len() * paths.len());
    for &a in paths {
        table.extend(paths.iter().map(|&b| steps(a, b)));
    }
    table
}

/// The splitmix64 stream with a fixed seed, so every run draws the same
/// paths.
struct Mix(u64);

impl Mix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn pick(&mut self, paths: &[Path]) -> Path {
        paths[(self.next() % paths.len() as u64) as usize]
    }
}

#[test]
fn t17_steps_vectors() {
    let v = vectors();
    let cases = v["steps"]["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 5 + 377);
    for case in cases {
        let (a, b) = (path_of(&case["a"]).unwrap(), path_of(&case["b"]).unwrap());
        assert_eq!(case["depth"], shared_depth(a, b), "{a:?} {b:?}");
        assert_eq!(case["steps"], steps(a, b), "{a:?} {b:?}");
        assert_eq!(steps(b, a), steps(a, b));
        assert_eq!(steps_by_places(a, b), steps(a, b), "{a:?} {b:?}");
    }

    // The third audit's vectors, as E55-T02 states them.
    let p = |a, b, c| Path::new(a, b, c).unwrap();
    assert_eq!(steps(p(1, 0, 0), p(1, 3, 0)), 1);
    assert_eq!(steps(p(1, 0, 0), p(1, 3, 7)), 2);
    assert_eq!(steps(p(1, 3, 0), p(1, 5, 2)), 3);
    assert_eq!(steps(p(1, 3, 7), p(1, 5, 2)), 4);
    assert_eq!(steps(p(1, 0, 0), p(12, 0, 0)), 2);
    // A place's own kind and its cousins: shared depth 1 for both, 1 step
    // and 4.
    assert_eq!(shared_depth(p(1, 0, 0), p(1, 3, 0)), 1);
    assert_eq!(shared_depth(p(1, 3, 7), p(1, 5, 2)), 1);
    // The ends: a path with itself, and two kinds of kinds in two blocks.
    assert_eq!(steps(p(1, 3, 7), p(1, 3, 7)), 0);
    assert_eq!(steps(p(1, 3, 7), p(12, 5, 2)), 6);
    // shared_depth is as it was.
    assert_eq!(shared_depth(p(1, 3, 7), p(1, 3, 7)), 3);
    assert_eq!(shared_depth(p(1, 3, 7), p(1, 3, 8)), 2);
    assert_eq!(shared_depth(p(1, 3, 7), p(12, 5, 2)), 0);
}

#[test]
fn t17_steps_is_a_distance_on_every_pair_of_one_block() {
    let v = vectors();
    let want = &v["steps"]["one_block"];

    let paths = block(1);
    let n = paths.len();
    let table = steps_table(&paths);
    assert_eq!(table.len(), 494_209);
    for (i, &a) in paths.iter().enumerate() {
        for (j, &b) in paths.iter().enumerate() {
            let d = table[i * n + j];
            // Zero only for equal paths.
            assert_eq!(d == 0, a == b, "{a:?} {b:?}");
            // The same both ways round.
            assert_eq!(d, table[j * n + i], "{a:?} {b:?}");
            // The formula, and the count made from the places themselves.
            assert_eq!(
                d,
                a.length() + b.length() - 2 * shared_depth(a, b),
                "{a:?} {b:?}"
            );
            assert_eq!(d, steps_by_places(a, b), "{a:?} {b:?}");
            assert!(d <= 4, "{a:?} {b:?}");
        }
    }

    // One byte per ordered pair, rows and columns in path order.
    let mut hash = Sha256::new();
    hash.update(&table);
    let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(digest, want["sha256"].as_str().unwrap());
    assert_eq!(
        digest,
        "a537b3041424ae861407c830e0ceb6de4d3d4cd85fff7869169daad41cc1e818"
    );
    // Every block has the same table: the steps inside a block do not
    // depend on which block it is.
    let all = Path::all();
    assert_eq!(all[..n], paths[..]);
    for (i, other) in all.chunks(n).enumerate().skip(1) {
        assert!(other.iter().all(|p| usize::from(p.slots()[0]) == i + 1));
        assert_eq!(steps_table(other), table, "block {}", i + 1);
    }
}

/// It runs in release (`cargo test --release`, as CI does), where it takes
/// under a second. An unoptimised build takes several seconds, so a debug
/// run skips it; `cargo test -- --include-ignored` runs it there anyway.
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "several seconds unoptimised; runs under cargo test --release"
)]
fn t17_no_way_round_is_shorter_on_every_three_paths_of_one_block() {
    let paths = block(1);
    let n = paths.len();
    let table = steps_table(&paths);
    // Going by way of a third path is never shorter: every one of the
    // 703^3 = 347,428,927 triples.
    let mut triples = 0u64;
    for i in 0..n {
        let from_a = &table[i * n..(i + 1) * n];
        for j in 0..n {
            let by_way = from_a[j];
            let from_b = &table[j * n..(j + 1) * n];
            let mut k = 0;
            while k < n {
                if from_a[k] > by_way + from_b[k] {
                    panic!("{:?} {:?} {:?}", paths[i], paths[j], paths[k]);
                }
                k += 1;
            }
            triples += n as u64;
        }
    }
    assert_eq!(triples, 347_428_927);
}

#[test]
fn t17_steps_tell_apart_pairs_that_shared_depth_ties() {
    let v = vectors();
    let want = &v["steps"]["one_block"]["pairs_by_depth_and_steps"];

    let paths = block(1);
    // Pairs of different paths, each counted once, by shared depth and
    // then by steps.
    let mut counts = [[0u32; 7]; 3];
    for (i, &a) in paths.iter().enumerate() {
        for &b in &paths[i + 1..] {
            counts[usize::from(shared_depth(a, b))][usize::from(steps(a, b))] += 1;
        }
    }
    // Shared depth 1: the block and one of its kinds, 1 step; the block and
    // a kind of a kind, or two kinds, 2; a kind and a kind of another kind,
    // 3; two kinds of kinds under different kinds, 4.
    assert_eq!(counts[1], [0, 26, 1001, 16_900, 219_700, 0, 0]);
    assert_eq!(counts[1].iter().sum::<u32>(), 237_627);
    assert_eq!(1001, 26 * 26 + 325);
    assert_eq!(16_900, 26 * 25 * 26);
    assert_eq!(219_700, 325 * 26 * 26);
    // Shared depth 2: a kind and one of its own kinds, 1 step; two kinds of
    // one kind, 2.
    assert_eq!(counts[2], [0, 676, 8450, 0, 0, 0, 0]);
    // In one block every two paths share the block.
    assert_eq!(counts[0], [0; 7]);
    assert_eq!(counts.iter().flatten().sum::<u32>(), 703 * 702 / 2);
    for (depth, row) in counts.iter().enumerate().skip(1) {
        let listed = want[depth.to_string()].as_object().unwrap();
        assert_eq!(listed.len(), row.iter().filter(|&&c| c != 0).count());
        for (d, &count) in row.iter().enumerate().filter(|(_, &c)| c != 0) {
            assert_eq!(listed[&d.to_string()], count, "depth {depth}, {d} steps");
        }
    }
}

/// The four-point rule of a tree: split any four paths into two pairs in
/// each of the three ways and add the steps of each split's pairs; the two
/// largest sums are equal.
fn four_point_sums(a: Path, b: Path, c: Path, d: Path) -> [u8; 3] {
    let mut sums = [
        steps(a, b) + steps(c, d),
        steps(a, c) + steps(b, d),
        steps(a, d) + steps(b, c),
    ];
    sums.sort_unstable();
    sums
}

#[test]
fn t17_the_four_point_rule_on_sampled_paths() {
    let all = Path::all();
    let one_block = block(12);
    let mut mix = Mix(0x4535_352D_5430_3220); // fixed seed
    for (paths, want_unequal) in [(&all, 41_774), (&one_block, 41_721)] {
        // Sets where the smallest sum is below the other two: without
        // some, the rule would hold for a count that never varies.
        let mut unequal = 0;
        for _ in 0..200_000 {
            let [a, b, c, d] = [0; 4].map(|_| mix.pick(paths));
            let sums = four_point_sums(a, b, c, d);
            assert_eq!(sums[1], sums[2], "{a:?} {b:?} {c:?} {d:?}");
            unequal += u32::from(sums[0] < sums[1]);
        }
        assert_eq!(unequal, want_unequal);
    }
    // And every set of four of one kind's 27 paths, 531,441 of them.
    let kind: Vec<Path> = one_block
        .iter()
        .copied()
        .filter(|p| p.slots()[1] == 5)
        .collect();
    assert_eq!(kind.len(), 27);
    for &a in &kind {
        for &b in &kind {
            for &c in &kind {
                for &d in &kind {
                    let sums = four_point_sums(a, b, c, d);
                    assert_eq!(sums[1], sums[2], "{a:?} {b:?} {c:?} {d:?}");
                }
            }
        }
    }
}

#[test]
fn t17_steps_say_nothing_of_which_blocks_are_alike() {
    // Two blocks share no slot, so every two of the 26 are 2 steps apart,
    // whichever modes they hold.
    let p = |x1| Path::new(x1, 0, 0).unwrap();
    for a in 1..=26 {
        for b in 1..=26 {
            assert_eq!(steps(p(a), p(b)), if a == b { 0 } else { 2 });
        }
    }
    // Between two blocks, the steps are the two lengths added: up from one
    // path past its block, and down to the other.
    for &a in &block(1) {
        for &b in &block(2) {
            assert_eq!(shared_depth(a, b), 0);
            assert_eq!(steps(a, b), a.length() + b.length());
        }
    }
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
    fn steps_count_the_places_not_shared(a in path(), b in path()) {
        let d = steps(a, b);
        prop_assert_eq!(d, steps_by_places(a, b));
        prop_assert_eq!(d, steps(b, a));
        prop_assert_eq!(d == 0, a == b);
        prop_assert_eq!(d, a.length() + b.length() - 2 * shared_depth(a, b));
        prop_assert!(d <= 6);
    }

    #[test]
    fn no_way_round_is_shorter(a in path(), b in path(), c in path()) {
        prop_assert!(steps(a, c) <= steps(a, b) + steps(b, c));
    }

    #[test]
    fn out_of_range_slots_are_invalid(a in -5i64..40, b in -5i64..40, c in -5i64..40) {
        let valid = (1..=26).contains(&a) && (0..=26).contains(&b) && (0..=26).contains(&c) && !(b == 0 && c != 0);
        prop_assert_eq!(Path::new(a, b, c).is_some(), valid);
    }
}
