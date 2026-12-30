//! E84-T06 exercises the spike's exact rule text on the workspace engine.
use pneuma_rules::{compile, parse_toml, run, Atom};

#[test]
fn only_a_complete_set_of_checked_constraints_allows_a_route() {
    let rules = include_str!("../../../spikes/local-http-api/src/routing.toml");
    let compiled = compile(parse_toml(rules).expect("trial rule text")).expect("trial rules");
    let names = [
        "admitted",
        "verified-task",
        "within-rates",
        "within-budget",
        "fits-context",
        "allows-disclosure",
    ];
    let all = (1 << names.len()) - 1;
    for mask in 0..=all {
        let mut facts = compiled.facts();
        for (i, name) in names.iter().enumerate() {
            if mask & (1 << i) != 0 {
                facts.insert(Atom::new([*name])).expect("checked fact");
            }
        }
        let result = run(&facts).expect("policy decision");
        assert_eq!(
            result.held().contains(&Atom::new(["eligible"])),
            mask == all,
            "{mask}"
        );
    }
}
