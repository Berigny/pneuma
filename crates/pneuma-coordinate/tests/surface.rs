//! The app's own tests of the crate's surface (Epic 43, E43-T01): cases the
//! crate's own tests did not hold, so that cargo-mutants finds no mutant
//! here that a test misses.

use pneuma_coordinate::{DictionaryDetail, Error, ExtensionDetail, Values};
use pneuma_evidence::Code;

#[test]
fn each_values_rule_reads_as_the_dictionary_writes_it() {
    for (rule, text) in [
        (Values::One, "one"),
        (Values::Set, "set"),
        (Values::Multiset, "multiset"),
    ] {
        assert_eq!(rule.as_str(), text);
        assert_eq!(rule.to_string(), text);
    }
}

#[test]
fn each_error_displays_its_code_and_members() {
    let cases = [
        (
            Error::Dictionary {
                detail: DictionaryDetail::NotPrime,
                core: None,
            },
            "P_COORDINATE_DICTIONARY (not-prime)",
        ),
        (
            Error::Dictionary {
                detail: DictionaryDetail::PrimeOrder,
                core: Some(Code::Parse),
            },
            "P_COORDINATE_DICTIONARY (prime-order, E_PARSE)",
        ),
        (Error::Syntax, "P_COORDINATE_SYNTAX"),
        (
            Error::UnknownFacet {
                facet: "a.b".to_owned(),
            },
            "P_COORDINATE_UNKNOWN_FACET (\"a.b\")",
        ),
        (
            Error::Cardinality {
                family: "mode".to_owned(),
            },
            "P_COORDINATE_CARDINALITY (mode)",
        ),
        (
            Error::NotExtension {
                detail: ExtensionDetail::Profile,
            },
            "P_COORDINATE_NOT_EXTENSION (profile)",
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
    }
    assert_eq!(DictionaryDetail::TooMany.to_string(), "too-many");
}

mod bound;

/// Starts first, by its name: the time bound of tests/bound/mod.rs.
#[test]
fn a_bound_stops_a_run_that_hangs() {
    bound::start();
}
