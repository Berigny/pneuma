//! The properties of foundation section 5.7 (docs/foundation.md) with
//! `proptest`.

#![allow(clippy::unwrap_used)]

mod common;

use common::cases;
use pneuma_screen::{leftovers, redact, scan, scan_without, Pattern};
use proptest::prelude::*;

#[test]
fn redact_is_idempotent_on_every_vector() {
    for case in cases() {
        let input = common::bytes(&case["input"]["bytes"]);
        let once = redact(&input);
        let twice = redact(&once.bytes);
        assert_eq!(once.bytes, twice.bytes, "{}", common::name(&case));
        assert!(twice.fixed, "{}", common::name(&case));
    }
}

#[test]
fn leftovers_match_expected_after_redaction() {
    for case in cases() {
        let input = common::bytes(&case["input"]["bytes"]);
        let red = redact(&input);
        let left = leftovers(&red.bytes);
        if let Some(expected) = case["expect"].get("leftovers") {
            let want = common::counts(expected);
            assert_eq!(left, want, "{}: leftovers", common::name(&case));
        } else {
            assert!(
                left.values().all(|&c| c == 0),
                "{}: leftovers {:?}",
                common::name(&case),
                left
            );
        }
    }
}

#[test]
fn no_finding_holds_input_bytes() {
    for case in cases() {
        let input = common::bytes(&case["input"]["bytes"]);
        let red = redact(&input);
        for h in scan(&input) {
            let secret = &input[h.start..h.end];
            assert!(
                !red.bytes.windows(secret.len()).any(|w| w == secret),
                "{}: secret bytes of {} remain in redacted output",
                common::name(&case),
                h.class.name()
            );
        }
    }
}

#[test]
fn scan_without_all_is_empty() {
    for case in cases() {
        let input = common::bytes(&case["input"]["bytes"]);
        assert!(scan_without(&input, Pattern::All).is_empty());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn redact_is_idempotent(bytes in prop::collection::vec(any::<u8>(), 0..256)) {
        let once = redact(&bytes);
        let twice = redact(&once.bytes);
        prop_assert_eq!(once.bytes, twice.bytes);
        prop_assert!(twice.fixed);
    }

    #[test]
    fn scan_without_all_is_empty_random(bytes in prop::collection::vec(any::<u8>(), 0..256)) {
        prop_assert!(scan_without(&bytes, Pattern::All).is_empty());
    }
}
