//! E92-T09 checks the exact applicability rule text on the workspace engine.
use pneuma_rules::{compile, parse_toml, run, Atom};

#[test]
fn every_checkout_observation_has_one_applicability_with_blockers_first() {
    let rules = include_str!("../../../spikes/local-http-api/src/applicability.toml");
    let compiled =
        compile(parse_toml(rules).expect("applicability text")).expect("applicability rules");
    assert_eq!(compiled.id(), "pneuma-rules-project-applicability/0");
    let cases = [
        ("unchanged", "unchanged", "none"),
        ("changed", "review", "review-linked-changes"),
        ("restored", "review", "review-restoration"),
        ("removed", "review", "replace-or-remove-link"),
        ("moved", "review", "confirm-moved-input"),
        ("diverged", "blocked", "reconcile-lineage"),
        ("unknown", "insufficient", "check-linked-inputs"),
        ("ambiguous", "insufficient", "disambiguate-links"),
        ("unlinked", "insufficient", "link-inputs"),
    ];
    for (kind, state, resolve) in cases {
        for scope in ["clear", "blocked"] {
            for working in ["clean", "dirty"] {
                let expected = match (scope, kind, working) {
                    ("blocked", _, _) => [
                        "applicability",
                        "blocked",
                        "conflict-or-scope",
                        "resolve-blocker",
                    ],
                    (_, "unchanged", "dirty") => {
                        ["applicability", "review", "dirty", "review-working-changes"]
                    }
                    _ => ["applicability", state, kind, resolve],
                };
                let mut facts = compiled.facts();
                facts
                    .insert(Atom::new(["checkout", kind, scope, working]))
                    .expect("one checked observation");
                let held = run(&facts).expect("one conclusion").held();
                assert_eq!(
                    held.into_iter()
                        .filter(|atom| atom.predicate() == "applicability")
                        .collect::<Vec<_>>(),
                    vec![Atom::new(expected)],
                    "{kind}, {scope}, {working}"
                );
            }
        }
    }
}
