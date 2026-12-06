//! Property tests for the walk checker: a refusal depends only on the steps
//! up to it, lawful walks are lawful in every prefix, and a walk written as
//! primes gets the verdict of the same walk written as steps.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use pneuma_lattice::{Category, Place, Position, Step, SLOTS};
use pneuma_walks::{check_prime_walk, check_steps, check_walk, derive_walk, Open, Verdict};
use proptest::prelude::*;

fn place() -> impl Strategy<Value = Place> {
    (1u8..=26, 0u8..=SLOTS, 0u8..=SLOTS).prop_map(|(b, s, t)| {
        let mut c = Category::block(b).unwrap();
        if s > 0 {
            c = c.kind(s).unwrap();
            if t > 0 {
                c = c.kind(t).unwrap();
            }
        }
        Place::new(c).unwrap()
    })
}

/// A step near the categories a walk is likely to be in: the core, a mode,
/// Text+Actions, a trio, a kind, or text that names no step.
fn step_text() -> impl Strategy<Value = String> {
    let category = prop_oneof![
        Just("b0"),
        Just("b1"),
        Just("b6"),
        Just("b12"),
        Just("b20"),
        Just("b12-s3"),
        Just("b12-s3-s5"),
        Just("b15"),
    ];
    prop_oneof![
        9 => (category, 0u8..10).prop_map(|(c, p)| format!("{c}.p{p}")),
        1 => Just("b27.p2".to_string()),
    ]
}

/// A derived walk cut short, then random steps after it.
fn walk() -> impl Strategy<Value = (Vec<String>, bool, bool, Open)> {
    (
        place(),
        0u32..=4,
        any::<bool>(),
        any::<bool>(),
        any::<prop::sample::Index>(),
        proptest::collection::vec(step_text(), 0..12),
        any::<bool>(),
    )
        .prop_map(|(p, k, truth, care, cut, tail, open_all)| {
            let derived = derive_walk(p, k, truth, care);
            let mut steps: Vec<String> = derived[..=cut.index(derived.len())]
                .iter()
                .map(|s| s.to_string())
                .collect();
            steps.extend(tail);
            let mut open: Vec<Category> = p.category().lineage().collect();
            if open_all {
                open.extend(
                    ["b12", "b20", "b12-s3", "b12-s3-s5"].map(|a| Category::parse(a).unwrap()),
                );
            }
            (steps, truth, care, Open::new(open))
        })
}

proptest! {
    #[test]
    fn a_refusal_depends_only_on_the_steps_up_to_it((steps, truth, care, open) in walk()) {
        let v = check_walk(&steps, &open, truth, care);
        match v {
            Verdict::Refused { at, .. } => {
                prop_assert!(at < steps.len().max(1));
                // The same refusal with nothing after the refused step.
                prop_assert_eq!(check_walk(&steps[..=at.min(steps.len() - 1)], &open, truth, care), v);
                // Everything before it is lawful.
                if at > 0 {
                    prop_assert!(!check_walk(&steps[..at], &open, truth, care).is_refused());
                }
            }
            _ => {
                for n in 1..steps.len() {
                    prop_assert!(!check_walk(&steps[..n], &open, truth, care).is_refused());
                }
            }
        }
    }

    #[test]
    fn primes_and_steps_give_the_same_verdict((steps, truth, care, open) in walk()) {
        let parsed: Vec<Option<Step>> = steps.iter().map(|s| Step::parse(s)).collect();
        if parsed.iter().all(|s| s.is_none_or(|s| s.category.is_lattice())) {
            let primes: Vec<u64> = parsed.iter().map(|s| s.map_or(4, |s| u64::from(s.prime()))).collect();
            prop_assert_eq!(check_prime_walk(&primes, &open, truth, care), check_walk(&steps, &open, truth, care));
        }
    }

    #[test]
    fn derived_walks_are_lawful_and_stop_only_for_a_missing_item(p in place(), k in 0u32..=40, truth in any::<bool>(), care in any::<bool>()) {
        let open = Open::new(p.category().lineage());
        let walk = derive_walk(p, k, truth, care);
        let v = check_steps(&walk, &open, truth, care);
        prop_assert!(!v.is_refused());
        prop_assert_eq!(matches!(v, Verdict::LawfulStopped { .. }), !(truth && care));
        // The walk ends on the place's care, or in the core's first pass.
        let last = *walk.last().unwrap();
        if truth && care {
            prop_assert_eq!(last, p.category().step(Position::CARE));
        } else {
            prop_assert_eq!(last.category, Category::CORE);
        }
    }
}
