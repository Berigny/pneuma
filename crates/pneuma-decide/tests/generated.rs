//! Properties over generated inputs (`docs/contracts/decide.md`, D39 and
//! D40, reading 87): each decided case's batch in a generated seeded order;
//! and any case's batch with a generated item or member taken out, which
//! the crate decides alike, or refuses, in a generated order.

// Reads the vector files and the rule sets from disk, which the library
// never does.
#![allow(clippy::disallowed_methods)]
#![allow(clippy::unwrap_used)]

mod common;

use std::sync::OnceLock;

use common::{cases, compiled, cut, decide, queries, seeded, shipped, Case, Decided};
use pneuma_decide::Refused;
use proptest::prelude::*;

/// Every case of the five sets that holds a batch, with its set.
fn all() -> &'static [(&'static str, Case)] {
    static ALL: OnceLock<Vec<(&'static str, Case)>> = OnceLock::new();
    ALL.get_or_init(|| {
        ["place", "evidence", "standing", "recall", "links"]
            .into_iter()
            .flat_map(|set| cases(set).into_iter().map(move |c| (set, c)))
            .filter(|(_, c)| c.json["input"].get("batch").is_some())
            .collect()
    })
}

/// The cases a set decides, as their vectors say.
fn decided() -> &'static [&'static (&'static str, Case)] {
    static DECIDED: OnceLock<Vec<&'static (&'static str, Case)>> = OnceLock::new();
    DECIDED.get_or_init(|| {
        all()
            .iter()
            .filter(|(_, c)| c.json["expect"].get("decision").is_some())
            .collect()
    })
}

/// The case's set run over `batch`, with the case's why-not queries.
fn run(set: &str, case: &Case, batch: &pneuma_evidence::json::Value) -> Result<Decided, Refused> {
    decide(
        set,
        compiled(set),
        &shipped().decay.windows,
        batch,
        &queries(&case.json),
    )
}

/// What a decision must keep in every order: the facts, the run with its
/// trace, the why-not answers, the decision and the stamp.
fn kept(d: &Decided) -> impl PartialEq + std::fmt::Debug + '_ {
    (&d.facts, &d.run, &d.why_not, &d.decision, &d.stamp)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// D39: a decided case's batch, every list and every object's members
    /// in a generated seeded order, decides as the batch does.
    #[test]
    fn d39_a_decided_batch_in_a_generated_order_decides_alike(which in 0usize..1000, seed in any::<u64>()) {
        let (set, case) = decided()[which % decided().len()];
        let a = run(set, case, case.batch()).unwrap();
        let b = run(set, case, &seeded(case.batch(), seed)).unwrap();
        prop_assert_eq!(kept(&a), kept(&b), "{}", case.name());
    }

    /// D40: any case's batch with one generated list item or object member
    /// taken out, at any depth, is decided or refused, the same twice, and
    /// the same batch in a generated seeded order alike: the same decision,
    /// or a refusal. A refusal's problems are in reading order, and a
    /// repeat is found against the well-formed items read before it, so
    /// another order may list other problems (reading 87).
    #[test]
    fn d40_a_batch_with_a_part_cut_decides_or_refuses_alike_in_any_order(
        which in 0usize..1000,
        at in any::<usize>(),
        seed in any::<u64>(),
    ) {
        let (set, case) = &all()[which % all().len()];
        let batch = cut(case.batch(), at);
        let a = run(set, case, &batch);
        let again = run(set, case, &batch);
        let b = run(set, case, &seeded(&batch, seed));
        match (&a, &again, &b) {
            (Ok(a), Ok(again), Ok(b)) => {
                prop_assert_eq!(kept(a), kept(again), "{}", case.name());
                prop_assert_eq!(kept(a), kept(b), "{}", case.name());
            }
            (Err(a), Err(again), Err(_)) => {
                prop_assert_eq!(a, again, "{}", case.name());
                prop_assert!(!a.problems.is_empty(), "{}", case.name());
            }
            _ => prop_assert!(false, "{}: decided in one order and refused in another", case.name()),
        }
    }
}
