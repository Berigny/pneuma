//! T9 to T13 (spec section 3.7): the walk checker against
//! `spikes/vectors/walks.json`, every derived walk, and each check shown to
//! decide something.

// Reads the vector files from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::PathBuf;

use pneuma_lattice::{Category, Place, Position, Step, MAX_DEPTH, SLOTS};
use pneuma_walks::{
    check_prime_walk, check_steps, check_walk, check_walk_without, derive_walk, Check, Half, Open,
    Reason, Rule, Verdict, MAX_CITATIONS,
};
use serde_json::Value;

fn read_json(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../spikes/vectors")
        .join(name);
    serde_json::from_slice(&std::fs::read(path).expect("vector file")).expect("vector JSON")
}

struct Case {
    name: String,
    rules: Vec<String>,
    open: Open,
    constraint: bool,
    adaptation: bool,
    steps: Option<Vec<String>>,
    primes: Option<Vec<u64>>,
    expect: Value,
}

fn cases() -> Vec<Case> {
    let walks = read_json("walks.json");
    walks["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .map(|c| Case {
            name: c["name"].as_str().unwrap().to_string(),
            rules: serde_json::from_value(c["rules"].clone()).unwrap(),
            open: Open::parse(
                c["open"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|a| a.as_str().unwrap()),
            )
            .expect("open set"),
            constraint: c["constraint"].as_bool().unwrap(),
            adaptation: c["adaptation"].as_bool().unwrap(),
            steps: c
                .get("steps")
                .map(|s| serde_json::from_value(s.clone()).unwrap()),
            primes: c
                .get("primes")
                .map(|p| serde_json::from_value(p.clone()).unwrap()),
            expect: c["expect"].clone(),
        })
        .collect()
}

/// A case's steps as strings; a number that is no lattice prime stays a
/// number, which names no step.
fn step_texts(case: &Case) -> Vec<String> {
    match (&case.steps, &case.primes) {
        (Some(steps), _) => steps.clone(),
        (None, Some(primes)) => primes
            .iter()
            .map(|&p| Step::from_lattice_prime(p).map_or_else(|| p.to_string(), |s| s.to_string()))
            .collect(),
        (None, None) => panic!("{}: no walk", case.name),
    }
}

fn json(v: Verdict) -> Value {
    serde_json::to_value(v).unwrap()
}

#[test]
fn t9_every_vector_gives_its_verdict() {
    let cases = cases();
    assert_eq!(cases.len(), 115);
    let mut checked_primes = 0;
    for case in &cases {
        if let Some(steps) = &case.steps {
            let got = check_walk(steps, &case.open, case.constraint, case.adaptation);
            assert_eq!(json(got), case.expect, "{} (steps)", case.name);
        }
        if let Some(primes) = &case.primes {
            // A prime names a step only in the lattice (spec section 0), so
            // only walks that stay in it carry primes, and their steps are
            // those primes' lattice steps.
            if let Some(steps) = &case.steps {
                let from_steps: Vec<u64> = steps
                    .iter()
                    .map(|t| {
                        let s = Step::parse(t).expect("a step");
                        assert!(
                            s.category.is_lattice(),
                            "{}: primes past the lattice",
                            case.name
                        );
                        u64::from(s.prime())
                    })
                    .collect();
                assert_eq!(&from_steps, primes, "{}", case.name);
            }
            let got = check_prime_walk(primes, &case.open, case.constraint, case.adaptation);
            assert_eq!(json(got), case.expect, "{} (primes)", case.name);
            checked_primes += 1;
        }
    }
    assert_eq!(checked_primes, 88);
}

/// W-T7, W-T9 and W-T11 have a different prefix or stopping point from
/// the closest existing vectors. Check the first refusal at its actual index.
#[test]
fn audit_walks_with_different_prefixes() {
    let opened = Open::parse(["b12"]).unwrap();
    // W-T8, W-T10, W-T12 and W-T13 reuse existing inputs with the
    // audit's extra block open, even though they never enter it.
    let fixtures = cases();
    for name in [
        "self-loop-node",
        "7-to-4-after-full-round",
        "inward-before-full-round",
        "inward-after-full-round",
    ] {
        let case = fixtures.iter().find(|c| c.name == name).unwrap();
        let primes = case.primes.as_ref().unwrap();
        let got = check_prime_walk(primes, &opened, true, true);
        assert_eq!(json(got), case.expect, "{name}");
    }
    for (primes, at, rule, reason) in [
        (&[41, 31, 37, 53, 883][..], 4, Rule::R9, Reason::Closed),
        (&[5, 1741][..], 1, Rule::R11, Reason::NotInDictionary),
    ] {
        assert_eq!(
            check_prime_walk(primes, &opened, true, true),
            Verdict::Refused { at, rule, reason }
        );
    }
    let restart = [
        5, 2, 3, 7, 11, 2, 3, 13, 17, 2, 3, 19, 23, 2, 3, 29, 5, 2, 3, 13,
    ];
    assert_eq!(
        check_prime_walk(&restart, &opened, true, true),
        Verdict::Lawful
    );
}

#[test]
fn reasons_are_those_walks_json_lists() {
    let walks = read_json("walks.json");
    let listed: Vec<&str> = walks["reasons"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["reason"].as_str().unwrap())
        .collect();
    let ours: Vec<&str> = Reason::ALL.iter().map(|r| r.as_str()).collect();
    assert_eq!(listed, ours);
    // Every reason is given by at least one vector.
    for reason in ours {
        assert!(
            cases().iter().any(|c| c.expect["reason"] == reason),
            "no vector is refused with {reason}"
        );
    }
}

/// A rule and a reason display as the codes the vectors hold, so a refusal
/// reads the same in a message as in `walks.json`.
#[test]
fn rules_and_reasons_display_as_their_codes() {
    let rules = [
        Rule::R1,
        Rule::R2,
        Rule::R3,
        Rule::R4,
        Rule::R5,
        Rule::R6,
        Rule::R7,
        Rule::R8,
        Rule::R9,
        Rule::R10,
        Rule::R11,
    ];
    let shown: BTreeSet<String> = rules.iter().map(ToString::to_string).collect();
    let named: BTreeSet<String> = cases().into_iter().flat_map(|c| c.rules).collect();
    assert_eq!(shown, named);

    let walks = read_json("walks.json");
    let listed: Vec<&str> = walks["reasons"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["reason"].as_str().unwrap())
        .collect();
    let shown: Vec<String> = Reason::ALL.iter().map(ToString::to_string).collect();
    assert_eq!(shown, listed);

    let mut refused = 0;
    for case in &cases() {
        let verdict = match (&case.steps, &case.primes) {
            (Some(steps), _) => check_walk(steps, &case.open, case.constraint, case.adaptation),
            (None, Some(primes)) => {
                check_prime_walk(primes, &case.open, case.constraint, case.adaptation)
            }
            (None, None) => panic!("{}: no walk", case.name),
        };
        if let Verdict::Refused { rule, reason, .. } = verdict {
            assert_eq!(format!("{rule}"), case.expect["rule"], "{}", case.name);
            assert_eq!(format!("{reason}"), case.expect["reason"], "{}", case.name);
            refused += 1;
        }
    }
    assert_eq!(refused, 85);
}

/// One passing and one refusing walk per rule. R5 and R8 name no reason of
/// their own: R5's refusing case is a move to node 4 that R5 does not allow
/// (refused under R6), and R8's is an inward hop after seven of the eight
/// nodes (refused under R7).
#[test]
fn every_rule_has_a_passing_and_a_refusing_case() {
    struct RuleCase {
        rule: Rule,
        pass: (&'static [u64], &'static [&'static str], bool, bool),
        refuse: (&'static [u64], &'static [&'static str], bool, bool),
        refused_at: usize,
        refused_by: Rule,
        reason: Reason,
    }
    let lawful_round_in_text: &[u64] = &[
        5, 2, 3, 13, 41, 31, 37, 43, 47, 31, 37, 53, 59, 31, 37, 61, 67, 31, 37, 71, 5,
    ];
    let table = [
        RuleCase {
            rule: Rule::R1,
            pass: (&[5, 2, 3, 13], &[], true, true),
            refuse: (&[5, 7], &[], true, true),
            refused_at: 1,
            refused_by: Rule::R1,
            reason: Reason::RestNodeNotToConstraint,
        },
        RuleCase {
            rule: Rule::R2,
            pass: (&[5, 2, 3], &[], true, true),
            refuse: (&[5, 2, 3], &[], true, false),
            refused_at: 2,
            refused_by: Rule::R2,
            reason: Reason::AdaptationUnearned,
        },
        RuleCase {
            rule: Rule::R3,
            pass: (&[5, 2, 3, 7], &[], true, true),
            refuse: (&[5, 2, 3, 11], &[], true, true),
            refused_at: 3,
            refused_by: Rule::R3,
            reason: Reason::AdaptationNotToOddNode,
        },
        RuleCase {
            rule: Rule::R4,
            pass: (&[5, 2, 3, 7, 11], &[], true, true),
            refuse: (&[5, 2, 3, 7, 13], &[], true, true),
            refused_at: 4,
            refused_by: Rule::R4,
            reason: Reason::StepNodeNotToNext,
        },
        RuleCase {
            rule: Rule::R5,
            pass: (&[5, 2, 3, 13, 17], &[], true, true),
            refuse: (&[5, 2, 3, 13, 17, 2, 3, 29, 17], &[], true, true),
            refused_at: 8,
            refused_by: Rule::R6,
            reason: Reason::NoSuchMove,
        },
        RuleCase {
            rule: Rule::R6,
            pass: (
                &[
                    5, 2, 3, 7, 11, 2, 3, 13, 17, 2, 3, 19, 23, 2, 3, 29, 5, 2, 3, 13, 5,
                ],
                &[],
                true,
                true,
            ),
            refuse: (&[5, 2, 3, 13, 5], &[], true, true),
            refused_at: 4,
            refused_by: Rule::R6,
            reason: Reason::DownBeforeFullRound,
        },
        RuleCase {
            rule: Rule::R7,
            pass: (&[5, 2, 3, 13, 17, 2, 3, 29, 41], &[], true, true),
            refuse: (&[5, 2, 3, 7, 11, 41], &[], true, true),
            refused_at: 5,
            refused_by: Rule::R7,
            reason: Reason::HopNotFromExit,
        },
        RuleCase {
            rule: Rule::R8,
            pass: (lawful_round_in_text, &[], true, true),
            refuse: (
                &[
                    5, 2, 3, 13, 41, 31, 37, 53, 59, 31, 37, 61, 67, 31, 37, 71, 5,
                ],
                &[],
                true,
                true,
            ),
            refused_at: 16,
            refused_by: Rule::R7,
            reason: Reason::InwardBeforeFullRound,
        },
        RuleCase {
            rule: Rule::R9,
            pass: (&[5, 2, 3, 13, 677, 661, 673], &["b12"], true, true),
            refuse: (&[5, 2, 3, 13, 677], &[], true, true),
            refused_at: 4,
            refused_by: Rule::R9,
            reason: Reason::Closed,
        },
        RuleCase {
            rule: Rule::R10,
            pass: (&[41, 31, 37], &[], true, true),
            refuse: (&[31], &[], true, true),
            refused_at: 0,
            refused_by: Rule::R10,
            reason: Reason::NotNode0,
        },
        RuleCase {
            rule: Rule::R11,
            pass: (&[5, 2, 3, 13, 137, 127, 131], &[], true, true),
            refuse: (&[5, 2, 3, 13, 137, 137], &[], true, true),
            refused_at: 5,
            refused_by: Rule::R11,
            reason: Reason::SelfLoop,
        },
    ];
    for c in &table {
        let (walk, open, constraint, adaptation) = c.pass;
        let open = Open::parse(open).unwrap();
        let v = check_prime_walk(walk, &open, constraint, adaptation);
        assert!(!v.is_refused(), "{}: passing case refused: {v:?}", c.rule);
        let (walk, open, constraint, adaptation) = c.refuse;
        let open = Open::parse(open).unwrap();
        let v = check_prime_walk(walk, &open, constraint, adaptation);
        assert_eq!(
            v,
            Verdict::Refused {
                at: c.refused_at,
                rule: c.refused_by,
                reason: c.reason
            },
            "{}: refusing case",
            c.rule
        );
    }
    // R11 in a kinds dictionary: steps, not primes, since kinds reuse the
    // lattice's primes. A lawful walk through a kind, and a step past the
    // last slot.
    let open = Open::parse(["b12", "b12-s3"]).unwrap();
    let kind = [
        "b12.p2",
        "b12.p0",
        "b12.p1",
        "b12.p5",
        "b12-s3.p2",
        "b12-s3.p0",
    ];
    assert_eq!(check_walk(&kind, &open, true, true), Verdict::Lawful);
    assert_eq!(
        check_walk(
            &["b12.p2", "b12.p0", "b12.p1", "b12.p5", "b12-s27.p2"],
            &open,
            true,
            true
        ),
        Verdict::Refused {
            at: 4,
            rule: Rule::R11,
            reason: Reason::NotInDictionary
        }
    );
    // Each vector's rule tags name rules that exist.
    for case in cases() {
        for r in &case.rules {
            let n: u8 = r
                .strip_prefix('R')
                .and_then(|n| n.parse().ok())
                .expect("a rule");
            assert!((1..=11).contains(&n), "{}: {r}", case.name);
        }
    }
}

fn every_place() -> Vec<Place> {
    let mut out = Vec::new();
    for b in 1..=26 {
        let block = Category::block(b).unwrap();
        out.push(block);
        for s in 1..=SLOTS {
            let k = block.kind(s).unwrap();
            out.push(k);
            for t in 1..=SLOTS {
                out.push(k.kind(t).unwrap());
            }
        }
    }
    assert_eq!(out.len(), 18_278);
    out.into_iter().map(|c| Place::new(c).unwrap()).collect()
}

/// The categories on a place's path that are not always open: the pairs,
/// trios and kinds a record there needs open.
fn needs_open(place: Place) -> Vec<Category> {
    place
        .category()
        .lineage()
        .filter(|&c| !Open::always_open(c))
        .collect()
}

#[test]
fn t10_every_derived_walk_is_lawful_and_stops_when_an_item_is_missing() {
    for place in every_place() {
        let needed = needs_open(place);
        let open = Open::new(needed.iter().copied());
        // Stopped walks do not depend on the citations or the place.
        assert_eq!(
            check_steps(&derive_walk(place, 3, false, true), &open, false, true),
            Verdict::LawfulStopped {
                missing: Half::Constraint
            }
        );
        assert_eq!(
            check_steps(&derive_walk(place, 3, false, false), &open, false, false),
            Verdict::LawfulStopped {
                missing: Half::Constraint
            }
        );
        assert_eq!(
            check_steps(&derive_walk(place, 3, true, false), &open, true, false),
            Verdict::LawfulStopped {
                missing: Half::Adaptation
            }
        );
        for k in 0..=MAX_CITATIONS {
            let walk = derive_walk(place, k, true, true);
            assert_eq!(
                check_steps(&walk, &open, true, true),
                Verdict::Lawful,
                "{place} k={k}"
            );
            // With one of its pairs, trios or kinds closed, the walk is
            // refused at the hop into it.
            for &closed in &needed {
                let open = Open::new(needed.iter().copied().filter(|&c| c != closed));
                let at = walk
                    .iter()
                    .position(|s| s.category == closed)
                    .expect("the walk enters every category on its path");
                assert_eq!(
                    check_steps(&walk, &open, true, true),
                    Verdict::Refused {
                        at,
                        rule: Rule::R9,
                        reason: Reason::Closed
                    },
                    "{place} k={k} with {closed} closed"
                );
            }
        }
    }
}

#[test]
fn derived_walks_have_the_spec_shape() {
    let place = Place::parse("b12-s3").unwrap();
    let walk: Vec<String> = derive_walk(place, 1, true, true)
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(
        walk.join(" "),
        "b0.p2 b0.p0 b0.p1 b0.p3 b0.p4 b0.p0 b0.p1 b0.p5 b12.p2 b12.p0 b12.p1 b12.p5 b12-s3.p2 b12-s3.p0 b12-s3.p1"
    );
    let primes: Vec<u32> = derive_walk(place, 1, true, true)
        .iter()
        .map(|s| s.prime())
        .collect();
    assert_eq!(
        primes,
        [5, 2, 3, 7, 11, 2, 3, 13, 677, 661, 673, 701, 137, 127, 131]
    );
    // Stopped walks: code 5 or 10.
    let text = Place::parse("b1").unwrap();
    let stopped = |t, c| {
        derive_walk(text, 4, t, c)
            .iter()
            .map(|s| s.prime())
            .collect::<Vec<_>>()
    };
    assert_eq!(stopped(false, true), [5]);
    assert_eq!(stopped(false, false), [5]);
    assert_eq!(stopped(true, false), [5, 2]);
    // At most 16 citation loops.
    assert_eq!(
        derive_walk(text, 20, true, true),
        derive_walk(text, 16, true, true)
    );
    assert_ne!(
        derive_walk(text, 15, true, true),
        derive_walk(text, 16, true, true)
    );
    let walk = derive_walk(text, 16, true, true);
    assert_eq!(walk.len(), 3 + 4 * 16 + 1 + 3);
}

#[test]
fn derived_walks_match_records_json() {
    let records = read_json("records.json");
    for r in records["records"].as_array().unwrap() {
        let rec = &r["record"];
        let constraint = rec["constraint"].as_bool().unwrap();
        let adaptation = rec["adaptation"].as_bool().unwrap();
        let k = rec["citations"].as_u64().unwrap() as u32;
        let mut places = vec![(
            "place".to_string(),
            rec["place"].as_str().unwrap().to_string(),
        )];
        for a in rec["also"].as_array().unwrap() {
            let a = a.as_str().unwrap();
            places.push((format!("also-{a}"), a.to_string()));
        }
        for (name, address) in places {
            let walk = derive_walk(Place::parse(&address).unwrap(), k, constraint, adaptation);
            let texts: Vec<String> = walk.iter().map(|s| s.to_string()).collect();
            assert_eq!(
                serde_json::json!(texts),
                r["expect"]["walks"][&name],
                "{} {name}",
                r["name"]
            );
            let primes: Vec<u32> = walk.iter().map(|s| s.prime()).collect();
            assert_eq!(
                serde_json::json!(primes),
                r["expect"]["primes"][&name],
                "{} {name}",
                r["name"]
            );
        }
    }
}

#[test]
fn t11_every_prefix_of_a_lawful_vector_is_lawful() {
    let mut checked = 0;
    for case in cases() {
        if case.expect["verdict"] == "refused" {
            continue;
        }
        let steps = step_texts(&case);
        for n in 1..steps.len() {
            let v = check_walk(&steps[..n], &case.open, case.constraint, case.adaptation);
            assert!(
                !v.is_refused(),
                "{}: prefix of {n} refused: {v:?}",
                case.name
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 262);
}

#[test]
fn t12_in_the_core_every_lawful_3_to_0_follows_a_7_to_0() {
    let core = Category::CORE;
    let open = Open::none();
    let mut frontier = vec![vec![core.step(Position::node(0))]];
    let (mut seen, mut with_3_to_0) = (0, 0);
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for walk in frontier {
            seen += 1;
            // A checker that lets through one walk too many can make the
            // enumeration grow for minutes before the count below fails.
            assert!(seen <= 371, "more than 371 lawful walks in the core");
            if walk.len() == 30 {
                continue;
            }
            for p in Position::all() {
                let mut candidate = walk.clone();
                candidate.push(core.step(p));
                if check_steps(&candidate, &open, true, true).is_refused() {
                    continue;
                }
                let nodes: Vec<Option<u8>> =
                    candidate.iter().map(|s| s.position.node_number()).collect();
                let last = nodes.len() - 1;
                if nodes[last - 1] == Some(3) && nodes[last] == Some(0) {
                    with_3_to_0 += 1;
                    assert!(
                        (1..last).any(|j| nodes[j - 1] == Some(7) && nodes[j] == Some(0)),
                        "a 3 to 0 with no 7 to 0 before it"
                    );
                }
                next.push(candidate);
            }
        }
        frontier = next;
    }
    assert_eq!((seen, with_3_to_0), (371, 17));
}

#[test]
fn t13_removing_any_one_check_fails_a_vector() {
    let cases = cases();
    let mut report = Vec::new();
    for check in Check::ALL {
        let failing = cases
            .iter()
            .filter(|c| {
                let steps = step_texts(c);
                json(check_walk_without(
                    &steps,
                    &c.open,
                    c.constraint,
                    c.adaptation,
                    check,
                )) != c.expect
            })
            .count();
        report.push((check, failing));
    }
    let silent: Vec<_> = report.iter().filter(|(_, n)| *n == 0).collect();
    assert!(
        silent.is_empty(),
        "checks that decide no vector: {silent:?}"
    );
    // With nothing removed, every vector passes.
    for c in &cases {
        assert_eq!(
            json(check_walk(
                &step_texts(c),
                &c.open,
                c.constraint,
                c.adaptation
            )),
            c.expect,
            "{}",
            c.name
        );
    }
}

#[test]
fn bad_steps_and_open_sets() {
    let open = Open::none();
    for text in [
        "b27.p2", "b1.p10", "b0-s1.p2", "b1-s0.p2", "b1.p٢", "b1.p2\n", "b1", "",
    ] {
        assert_eq!(
            check_walk(&[text], &open, true, true),
            Verdict::Refused {
                at: 0,
                rule: Rule::R11,
                reason: Reason::NotInDictionary
            },
            "{text:?}"
        );
    }
    assert_eq!(Open::parse(["b12", "b99"]), None);
    assert!(Open::always_open(Category::CORE));
    assert!(Open::always_open(Category::block(6).unwrap()));
    assert!(!Open::always_open(Category::block(7).unwrap()));
    assert!(!Open::always_open(Category::parse("b1-s1").unwrap()));
    assert_eq!(MAX_DEPTH, 3);
}
