//! The admission guard reads the requested atom, even if its pair key
//! also has an undecided record. See E57 finding 04, section 5.3.

use std::collections::BTreeSet;

use pneuma_rules::{compile, parse_toml, run, Atom};

const SET: &str = include_str!("fixtures/pair-admission.toml");

#[test]
fn one_pair_key_holds_a_winner_and_an_undecided_sibling() {
    for engine in ["pneuma-reason/0", "pneuma-reason/1"] {
        let source = SET.replace("pneuma-reason/0", engine);
        let rules = compile(parse_toml(&source).unwrap()).unwrap();
        for requests in [
            vec![],
            vec!["second"],
            vec!["first"],
            vec!["second", "first"],
        ] {
            let mut facts = rules.facts();
            for item in &requests {
                facts.insert(Atom::new(["requested", *item])).unwrap();
            }
            let result = run(&facts).unwrap();
            let mut expected = BTreeSet::from([Atom::new(["trusted", "first"])]);
            if requests.contains(&"first") {
                expected.insert(Atom::new(["admitted", "first"]));
            }
            assert_eq!(result.held(), expected, "{engine} {requests:?}");
            let records = result.undecided();
            assert_eq!(records.len(), 1);
            assert_eq!(records[0].conflict, "pair");
            assert!(records[0].key.is_empty());
            assert_eq!(records[0].heads, [Atom::new(["trusted", "second"])]);
            assert_eq!(records[0].rules, ["other", "tied"]);
        }
    }
}
