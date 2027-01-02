//! Independent finite controls for the walk review. A single category stay
//! starts at node 0. Use 8 for constraint and 9 for adaptation in this model.
use std::collections::BTreeSet;

use pneuma_lattice::Place;
use pneuma_walks::{
    check_prime_walk, check_steps, check_walk, derive_walk, Half, Open, Reason, Rule, Verdict,
};

const PRIMES: [u64; 10] = [5, 7, 11, 13, 17, 19, 23, 29, 2, 3];
const SHORT_WRITE: &[&str] = &["p2", "p0", "p1", "p5"];
const LONG_WRITE: &[&str] = &["p2", "p0", "p1", "p3", "p4", "p0", "p1", "p5"];
const SHORT_READ: &[&str] = &["p6", "p0", "p1", "p9"];
const LONG_READ: &[&str] = &["p6", "p0", "p1", "p7", "p8", "p0", "p1", "p9"];

fn refused(at: usize, rule: Rule, reason: Reason) -> Verdict {
    Verdict::Refused { at, rule, reason }
}

fn steps(category: &str, positions: &[&str]) -> Vec<String> {
    positions
        .iter()
        .map(|p| format!("{category}.{p}"))
        .collect()
}

fn after(walk: &[String], step: &str, open: &Open) -> Verdict {
    let mut candidate = walk.to_vec();
    candidate.push(step.to_owned());
    check_walk(&candidate, open, true, true)
}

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
                assert_eq!(pass, refused(1, Rule::R2, Reason::ConstraintUnearned));
            } else if !adaptation {
                assert_eq!(pass, waiting(Half::Adaptation));
                assert_eq!(
                    check(&["b0.p2", "b0.p0", "b0.p1"]),
                    refused(2, Rule::R2, Reason::AdaptationUnearned)
                );
            } else {
                assert_eq!(pass, Verdict::Lawful);
                assert_eq!(check(&["b0.p2", "b0.p0", "b0.p1"]), Verdict::Lawful);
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
fn all_incomplete_node_seven_masks_follow_current_routes_and_openings() {
    let basic = Open::none();
    let expanded = Open::parse(["b1-s3", "b12", "b7"]).unwrap();
    for (mask, write, read) in [
        (0x99, SHORT_WRITE, SHORT_READ),
        (0x9f, LONG_WRITE, SHORT_READ),
        (0xf9, SHORT_WRITE, LONG_READ),
    ] {
        let mut core = steps("b0", write);
        core.extend(steps("b0", read));
        let entry = core.len();
        assert_eq!(check_walk(&core, &basic, true, true), Verdict::Lawful);
        assert_eq!(after(&core, "b1.p2", &basic), Verdict::Lawful);
        assert_eq!(
            after(&core, "b12.p2", &basic),
            refused(entry, Rule::R9, Reason::Closed)
        );
        assert_eq!(after(&core, "b12.p2", &expanded), Verdict::Lawful);

        let mut mode = core;
        mode.extend(steps("b1", write));
        mode.extend(steps("b1", read));
        let at = mode.len();
        assert_eq!(check_walk(&mode, &basic, true, true), Verdict::Lawful);
        for (next, rule, reason) in [
            ("b0.p2", Rule::R7, Reason::InwardBeforeFullRound),
            ("b1.p2", Rule::R6, Reason::DownBeforeFullRound),
            ("b1.p6", Rule::R6, Reason::NoSuchMove),
            ("b7.p2", Rule::R9, Reason::NoRoute),
            ("b1-s4.p2", Rule::R9, Reason::Closed),
        ] {
            assert_eq!(
                after(&mode, next, &expanded),
                refused(at, rule, reason),
                "mask {mask:#04x}: {next}"
            );
        }
        for next in ["b1-s3.p2", "b12.p2"] {
            assert_eq!(
                after(&mode, next, &basic),
                refused(at, Rule::R9, Reason::Closed)
            );
            assert_eq!(after(&mode, next, &expanded), Verdict::Lawful);
            assert_eq!(
                after(&mode, next, &basic),
                refused(at, Rule::R9, Reason::Closed)
            );
        }
    }
}

#[test]
fn full_round_survives_local_returns_and_resets_on_each_entry() {
    let open = Open::none();
    let mut walk = steps("b1", LONG_WRITE);
    walk.extend(steps("b1", LONG_READ));
    assert_eq!(
        after(&walk, "b1.p6", &open),
        refused(walk.len(), Rule::R6, Reason::NoSuchMove)
    );
    assert_eq!(after(&walk, "b0.p2", &open), Verdict::Lawful);
    walk.extend(steps("b1", SHORT_WRITE)); // 7 to 0, then back to 3.
    assert_eq!(after(&walk, "b1.p2", &open), Verdict::Lawful);

    walk.extend(steps("b0", SHORT_WRITE)); // Inward into a fresh core stay.
    assert_eq!(check_walk(&walk, &open, true, true), Verdict::Lawful);
    assert_eq!(
        after(&walk, "b0.p2", &open),
        refused(walk.len(), Rule::R6, Reason::DownBeforeFullRound)
    );
    let mut complete = walk.clone();
    walk.extend(steps("b1", SHORT_WRITE)); // Re-enter the previously completed mode.
    assert_eq!(check_walk(&walk, &open, true, true), Verdict::Lawful);
    assert_eq!(
        after(&walk, "b1.p2", &open),
        refused(walk.len(), Rule::R6, Reason::DownBeforeFullRound)
    );
    assert_eq!(
        after(&walk, "b0.p2", &open),
        refused(walk.len(), Rule::R7, Reason::InwardBeforeFullRound)
    );

    complete.extend(steps("b1", LONG_WRITE));
    complete.extend(steps("b1", LONG_READ));
    assert_eq!(after(&complete, "b0.p2", &open), Verdict::Lawful);
}

#[test]
fn first_refusal_wins_over_later_errors_and_competing_checks() {
    let basic = Open::none();
    let expanded = Open::parse(["b12"]).unwrap();
    for (prefix, open, constraint, adaptation, expected) in [
        (
            &["b12.p0"][..],
            &basic,
            true,
            true,
            refused(0, Rule::R9, Reason::Closed),
        ),
        (
            &["b1.p2", "b1.p2"][..],
            &basic,
            false,
            false,
            refused(1, Rule::R11, Reason::SelfLoop),
        ),
        (
            &["b1.p2", "b7.p1"][..],
            &basic,
            false,
            false,
            refused(1, Rule::R7, Reason::HopNotFromExit),
        ),
        (
            &["b1.p2", "b1.p0", "b1.p1", "b1.p5", "b7.p1"][..],
            &basic,
            true,
            true,
            refused(4, Rule::R9, Reason::NoRoute),
        ),
        (
            &["b1.p2", "b1.p0", "b1.p1", "b1.p5", "b12.p1"][..],
            &basic,
            true,
            true,
            refused(4, Rule::R9, Reason::Closed),
        ),
        (
            &["b1.p2", "b1.p0", "b1.p1", "b1.p5", "b12.p1"][..],
            &expanded,
            true,
            true,
            refused(4, Rule::R7, Reason::NotNode0),
        ),
        (
            &["b1.p2", "b1.p0", "b1.p1", "b1.p5", "b0.p1"][..],
            &basic,
            true,
            true,
            refused(4, Rule::R7, Reason::NotNode0),
        ),
        (
            &["b1.p2", "b1.p1"][..],
            &basic,
            false,
            false,
            refused(1, Rule::R1, Reason::RestNodeNotToConstraint),
        ),
        (
            &["b1.p2", "b1.p0", "b1.p5"][..],
            &basic,
            true,
            false,
            refused(2, Rule::R1, Reason::ConstraintNotToAdaptation),
        ),
        (
            &["b1.p2", "b1.invalid"][..],
            &basic,
            true,
            true,
            refused(1, Rule::R11, Reason::NotInDictionary),
        ),
    ] {
        let mut candidate = prefix.to_vec();
        candidate.push("invalid");
        assert_eq!(
            check_walk(&candidate, open, constraint, adaptation),
            expected,
            "{candidate:?}"
        );
    }
    assert_eq!(
        check_prime_walk(&[5, 7, u64::MAX], &basic, true, true),
        refused(1, Rule::R1, Reason::RestNodeNotToConstraint)
    );
    assert_eq!(
        check_prime_walk(&[5, u64::MAX, 7], &basic, true, true),
        refused(1, Rule::R11, Reason::NotInDictionary)
    );
}

#[test]
fn largest_citation_count_saturates_without_changing_stopped_prefixes() {
    let place = Place::parse("b12-s3").unwrap();
    let open = Open::parse(["b12", "b12-s3"]).unwrap();
    let uncited = derive_walk(place, 0, true, true);
    let below_cap = derive_walk(place, 15, true, true);
    let cap = derive_walk(place, 16, true, true);
    let max = derive_walk(place, u32::MAX, true, true);
    assert_eq!(cap.len() - uncited.len(), 16 * 4);
    assert_eq!(cap.len() - below_cap.len(), 4);
    assert_eq!(max, cap);
    assert_eq!(check_steps(&max, &open, true, true), Verdict::Lawful);
    for (constraint, adaptation, primes, missing) in [
        (false, false, &[5][..], Half::Constraint),
        (false, true, &[5][..], Half::Constraint),
        (true, false, &[5, 2][..], Half::Adaptation),
    ] {
        let stopped = derive_walk(place, u32::MAX, constraint, adaptation);
        assert_eq!(
            stopped.iter().map(|step| step.prime()).collect::<Vec<_>>(),
            primes
        );
        assert_eq!(
            check_steps(&stopped, &Open::none(), constraint, adaptation),
            Verdict::LawfulStopped { missing }
        );
    }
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
