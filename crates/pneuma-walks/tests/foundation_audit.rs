//! Independent finite controls for the walk review. A single category stay
//! starts at node 0. Use 8 for constraint and 9 for adaptation in this model.
use std::collections::BTreeSet;

use pneuma_walks::{check_prime_walk, check_walk, Half, Open, Verdict};

const PRIMES: [u64; 10] = [5, 7, 11, 13, 17, 19, 23, 29, 2, 3];

#[test]
fn prefix_waits_only_at_the_next_unearned_half() {
    for constraint in [false, true] {
        for adaptation in [false, true] {
            let check = |steps: &[&str]| check_walk(steps, &Open::none(), constraint, adaptation);
            let waiting = |missing| Verdict::LawfulStopped { missing };
            assert_eq!(
                check(&["b0.p2"]),
                if constraint {
                    Verdict::Lawful
                } else {
                    waiting(Half::Constraint)
                }
            );
            let pass = check(&["b0.p2", "b0.p0"]);
            if !constraint {
                assert!(pass.is_refused());
            } else if !adaptation {
                assert_eq!(pass, waiting(Half::Adaptation));
            } else {
                assert_eq!(pass, Verdict::Lawful);
            }
        }
    }
}

#[test]
fn every_reachable_stay_agrees_with_the_checker() {
    // The two rest nodes in each half allow the same following odd nodes.
    // Remember that half only at the centre. Track prior return independently.
    let mut todo = vec![(0_usize, 1_u8, false, false, vec![5_u64])];
    let mut seen = BTreeSet::new();
    let mut ordinary = BTreeSet::new();
    let mut edges = BTreeSet::new();
    let mut terminals = BTreeSet::new();
    while let Some((at, mask, read_half, returned, walk)) = todo.pop() {
        if !seen.insert((at, mask, read_half, returned)) {
            continue;
        }
        ordinary.insert((at, mask, read_half));
        if matches!(at, 3 | 7) {
            assert_ne!(mask & (1 << 3), 0);
        }
        if at == 7 && mask != 255 {
            terminals.insert(mask);
        }
        for (next, prime) in PRIMES.iter().enumerate() {
            let expected = match at {
                0 | 2 | 4 | 6 => next == 8,
                8 => next == 9,
                9 if read_half => matches!(next, 5 | 7),
                9 => matches!(next, 1 | 3),
                1 | 5 => next == at + 1,
                3 if next == 4 => true,
                3 | 7 => next == 0 && mask == 255,
                _ => unreachable!(),
            };
            let mut candidate = walk.clone();
            candidate.push(*prime);
            let actual = check_prime_walk(&candidate, &Open::none(), true, true);
            assert_eq!(actual == Verdict::Lawful, expected, "{candidate:?}");
            if !expected {
                assert!(actual.is_refused());
                continue;
            }
            edges.insert((at, mask, read_half, next));
            if at == 3 && next == 0 {
                assert!(returned);
            }
            let visited = if next < 8 { mask | (1 << next) } else { mask };
            let half = next == 8 && at >= 4 || next == 9 && read_half;
            todo.push((
                next,
                visited,
                half,
                returned || at == 7 && next == 0,
                candidate,
            ));
        }
    }
    assert_eq!((ordinary.len(), edges.len(), seen.len()), (41, 47, 42));
    assert_eq!(terminals, BTreeSet::from([0x99, 0x9f, 0xf9]));
}

#[test]
fn incomplete_node_seven_has_different_routes_in_core_and_mode() {
    // Short write and read passes end with 0, 3, 4, 7 visited.
    let stay = ["p2", "p0", "p1", "p5", "p6", "p0", "p1", "p9"];
    let mut walk = stay.map(|part| format!("b0.{part}")).to_vec();
    let check = |prefix: &[String], step: &str, open: &Open| {
        let mut test = prefix.to_vec();
        test.push(step.into());
        check_walk(&test, open, true, true)
    };
    let basic = Open::none();
    assert_eq!(check(&walk, "b1.p2", &basic), Verdict::Lawful);
    walk.extend(stay.map(|part| format!("b1.{part}")));
    assert_eq!(check_walk(&walk, &basic, true, true), Verdict::Lawful);
    assert!(check(&walk, "b0.p2", &basic).is_refused());
    assert!(check(&walk, "b1.p2", &basic).is_refused());
    assert!(check(&walk, "b12.p2", &basic).is_refused());
    let expanded = Open::parse(["b12"]).unwrap();
    assert_eq!(check(&walk, "b12.p2", &expanded), Verdict::Lawful);
    assert!(check(&walk, "b7.p2", &expanded).is_refused());
}

#[test]
fn equal_factors_do_not_identify_a_walk() {
    let mut a = [
        5, 2, 3, 7, 11, 2, 3, 7, 11, 2, 3, 13, 17, 2, 3, 19, 23, 2, 3, 29, 5,
    ];
    let mut b = [
        5, 2, 3, 7, 11, 2, 3, 13, 17, 2, 3, 19, 23, 2, 3, 29, 5, 2, 3, 7, 11,
    ];
    for steps in [&a, &b] {
        assert_eq!(
            check_prime_walk(steps, &Open::none(), true, true),
            Verdict::Lawful
        );
    }
    assert_ne!(a.last(), b.last());
    a.sort_unstable();
    b.sort_unstable();
    assert_eq!(a, b);
}

#[test]
fn mode_overlap_is_not_route_distance() {
    use pneuma_lattice::{lattice_routes, modes_of, BLOCKS};
    let mut coords = BTreeSet::new();
    let mut grid = BTreeSet::new();
    let point = |block| {
        let mut p = [0_i8; 3];
        for mode in modes_of(block) {
            let i = usize::from(mode.block() - 1);
            p[i % 3] += if i < 3 { 1 } else { -1 };
        }
        p
    };
    for b in 0..BLOCKS {
        assert!(coords.insert(point(b)));
        for c in b + 1..BLOCKS {
            let distance: u8 = point(b)
                .into_iter()
                .zip(point(c))
                .map(|(a, z)| a.abs_diff(z))
                .sum();
            if distance == 1 {
                grid.insert([b, c]);
            }
        }
    }
    let routes: BTreeSet<_> = lattice_routes().into_iter().collect();
    assert!(grid.is_subset(&routes));
    assert_eq!((coords.len(), grid.len(), routes.len()), (27, 54, 74));
    assert!(routes
        .difference(&grid)
        .all(|&[inner, outer]| inner == 0 && outer > 6));
}
