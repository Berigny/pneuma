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

// Reads the vector file from disk, which the library never does.
#![allow(clippy::disallowed_methods)]

use std::path::PathBuf;

use pneuma_depth::{shared_depth, shared_depth_by_z, Path, PATHS};
use serde_json::Value;
use sha2::{Digest, Sha256};

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "over a minute unoptimised; runs under cargo test --release"
)]
fn t14_every_ordered_pair_of_the_valid_paths() {
    let vectors =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spikes/vectors/shared-depth.json");
    let want: Value = serde_json::from_slice(&std::fs::read(vectors).unwrap()).unwrap();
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
