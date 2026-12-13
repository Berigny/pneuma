//! The spellings of `docs/contracts/reason.md`, sections 1.1, 1.2 and 1.4:
//! names, variables, tokens and constants, the set's id, and the values of
//! each argument kind. Every spelling is printable ASCII, so each check
//! reads bytes.

use std::collections::{BTreeMap, BTreeSet};

use crate::set::Kind;

/// The longest name, variable or token.
pub(crate) const MAX_NAME: usize = 64;
/// The longest constant.
pub(crate) const MAX_CONSTANT: usize = 128;
/// The largest integer every JSON reader holds exactly: 2^53 - 1.
pub(crate) const SAFE_INT: i64 = (1 << 53) - 1;
/// The two comparisons a body may hold.
pub(crate) const COMPARISONS: [&str; 2] = ["at-least", "below"];
/// The prefix of the built-in that reads an undecided key.
pub(crate) const UNDECIDED: &str = "undecided:";
/// The prefix of the status built-in that reads whether a claim was
/// unknown (`pneuma-reason/1`).
pub(crate) const UNKNOWN: &str = "unknown:";
/// The prefix of the status built-in that reads whether a claim was
/// unresolved (`pneuma-reason/1`).
pub(crate) const UNRESOLVED: &str = "unresolved:";
/// The values of the kind `mode`.
pub(crate) const MODES: [&str; 6] = [
    "Text",
    "Images",
    "Sound",
    "Motion",
    "Measurements",
    "Actions",
];
/// The values of the kind `source`: design section 9's place sources.
pub(crate) const SOURCES: [&str; 3] = ["default", "model", "person"];

fn lower_or_digit(b: u8) -> bool {
    b.is_ascii_lowercase() || b.is_ascii_digit()
}

/// Printable ASCII other than the space, the quote and the backslash.
fn plain(b: u8) -> bool {
    (0x21..=0x7e).contains(&b) && b != b'"' && b != b'\\'
}

/// Words of `[a-z0-9]+` joined by single separators, none at either end.
fn words(b: &[u8], separators: &[u8]) -> bool {
    let mut after_separator = true;
    for &c in b {
        if separators.contains(&c) {
            if after_separator {
                return false;
            }
            after_separator = true;
        } else if lower_or_digit(c) {
            after_separator = false;
        } else {
            return false;
        }
    }
    !after_separator
}

/// `[a-z][a-z0-9]*([_-][a-z0-9]+)*`, at most 64 characters.
pub(crate) fn is_name(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() <= MAX_NAME && b.first().is_some_and(u8::is_ascii_lowercase) && words(b, b"_-")
}

/// A name that is not one of the comparisons: what a predicate, or an
/// atom's first element outside a body, may be called.
pub(crate) fn is_predicate_name(s: &str) -> bool {
    is_name(s) && !COMPARISONS.contains(&s)
}

/// Whether an argument is a variable: it starts with `?`.
pub(crate) fn is_var(s: &str) -> bool {
    s.starts_with('?')
}

/// `?[a-z][a-z0-9_]*`, at most 64 characters.
pub(crate) fn is_variable(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 2
        && b.len() <= MAX_NAME
        && b[0] == b'?'
        && b[1].is_ascii_lowercase()
        && b[2..].iter().all(|&c| lower_or_digit(c) || c == b'_')
}

/// An enum's value: a letter or digit, then printable ASCII without space,
/// quote or backslash, at most 64 characters.
pub(crate) fn is_token(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() <= MAX_NAME
        && b.first().is_some_and(u8::is_ascii_alphanumeric)
        && b.iter().all(|&c| plain(c))
}

/// A constant: printable ASCII without space, quote or backslash, not
/// starting with `?`, at most 128 characters.
pub(crate) fn is_constant(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() <= MAX_CONSTANT && b.first().is_some_and(|&c| c != b'?') && b.iter().all(|&c| plain(c))
}

/// `0|[1-9][0-9]*`, of any length.
pub(crate) fn is_decimal(s: &str) -> bool {
    let b = s.as_bytes();
    match b {
        [b'0'] => true,
        [first, rest @ ..] => (b'1'..=b'9').contains(first) && rest.iter().all(u8::is_ascii_digit),
        [] => false,
    }
}

/// `pneuma-rules-<name>/<n>`: `<name>` lowercase letters and digits in
/// hyphen-joined words, `<n>` a decimal without leading zeros.
pub(crate) fn is_set_id(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("pneuma-rules-") else {
        return false;
    };
    let Some((name, n)) = rest.split_once('/') else {
        return false;
    };
    words(name.as_bytes(), b"-") && is_decimal(n)
}

/// `sha256:` and 64 lowercase hex digits.
fn is_record(s: &str) -> bool {
    s.strip_prefix("sha256:").is_some_and(|hex| {
        hex.len() == 64
            && hex
                .bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    })
}

/// A decimal from `low` to 26, without leading zeros.
fn up_to_26(s: &str, low: u8) -> bool {
    let b = s.as_bytes();
    let value = match b {
        [d] if d.is_ascii_digit() => d - b'0',
        [t, d] if (b'1'..=b'2').contains(t) && d.is_ascii_digit() => (t - b'0') * 10 + (d - b'0'),
        _ => return false,
    };
    (low..=26).contains(&value)
}

/// A category address (`docs/spikes/codes-and-walks.md`, section 1): `b0`
/// to `b26`, then zero, one or two of `-s1` to `-s26`, nothing under `b0`.
fn is_address(s: &str) -> bool {
    let Some(rest) = s.strip_prefix('b') else {
        return false;
    };
    let mut parts = rest.split('-');
    let block = parts.next().unwrap_or_default();
    if !up_to_26(block, 0) {
        return false;
    }
    let mut count = 0;
    for part in parts {
        count += 1;
        if count > 2 || block == "0" {
            return false;
        }
        if !part.strip_prefix('s').is_some_and(|n| up_to_26(n, 1)) {
            return false;
        }
    }
    true
}

/// Whether a constant is a value of a kind. An enum the set does not
/// declare takes no value.
pub(crate) fn is_value(
    kind: &Kind,
    value: &str,
    enums: &BTreeMap<String, BTreeSet<String>>,
) -> bool {
    match kind {
        Kind::Record => is_record(value),
        Kind::Seq | Kind::Period | Kind::Count => is_decimal(value),
        Kind::Address => is_address(value),
        Kind::Mode => MODES.contains(&value),
        Kind::Source => SOURCES.contains(&value),
        Kind::Enum(name) => enums.get(name).is_some_and(|values| values.contains(value)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_hyphen_or_underscore_joined_words() {
        for good in ["a", "a1", "q_no", "x-y", "a-b_c", &"a".repeat(64)] {
            assert!(is_name(good), "{good}");
        }
        for bad in [
            "",
            "A",
            "1a",
            "a-",
            "a--b",
            "a_-b",
            "_a",
            "a b",
            "a.b",
            &"a".repeat(65),
        ] {
            assert!(!is_name(bad), "{bad}");
        }
        assert!(!is_predicate_name("below") && !is_predicate_name("at-least"));
        assert!(is_predicate_name("above"));
    }

    #[test]
    fn variables_tokens_and_constants() {
        assert!(is_variable("?t") && is_variable("?a_1") && is_var("?"));
        assert!(!is_variable("?") && !is_variable("?T") && !is_variable("?1") && !is_variable("t"));
        assert!(!is_variable(&format!("?{}", "a".repeat(64))));
        assert!(is_token("Text") && is_token("9x!") && !is_token("") && !is_token("-x"));
        assert!(!is_token("a b") && !is_token("a\"b") && !is_token(&"a".repeat(65)));
        assert!(is_constant("t1") && is_constant("#x") && is_constant(&"a".repeat(128)));
        assert!(!is_constant("?t") && !is_constant("") && !is_constant("a\\b"));
        assert!(!is_constant(&"a".repeat(129)) && !is_constant("caf\u{e9}"));
    }

    #[test]
    fn ids_decimals_and_kinds() {
        assert!(is_set_id("pneuma-rules-x19/0") && is_set_id("pneuma-rules-a-b2/10"));
        for bad in [
            "rules-p/0",
            "pneuma-rules-P/0",
            "pneuma-rules-/0",
            "pneuma-rules-a/01",
            "pneuma-rules-a--b/1",
            "pneuma-rules-a_b/1",
            "pneuma-rules-a/",
            "pneuma-rules-a",
        ] {
            assert!(!is_set_id(bad), "{bad}");
        }
        assert!(is_decimal("0") && is_decimal("18446744073709551616"));
        assert!(!is_decimal("") && !is_decimal("01") && !is_decimal("-1") && !is_decimal("1a"));
        let enums = BTreeMap::from([("thing".to_string(), BTreeSet::from(["t1".to_string()]))]);
        let record = format!("sha256:{}", "0a".repeat(32));
        assert!(is_value(&Kind::Record, &record, &enums));
        assert!(!is_value(&Kind::Record, &record.to_uppercase(), &enums));
        for good in ["b0", "b26", "b1-s1", "b26-s26-s26", "b10-s19"] {
            assert!(is_value(&Kind::Address, good, &enums), "{good}");
        }
        for bad in [
            "b",
            "b27",
            "b01",
            "b0-s1",
            "b1-s0",
            "b1-s27",
            "b1-s1-s1-s1",
            "b1-",
            "b1-x1",
            "c1",
            // One character that is not a digit, though it sorts just
            // above them.
            "b:",
            "bA",
            "b1-s:",
            "b1-sA",
        ] {
            assert!(!is_value(&Kind::Address, bad, &enums), "{bad}");
        }
        assert!(is_value(&Kind::Mode, "Text", &enums) && !is_value(&Kind::Mode, "text", &enums));
        assert!(
            is_value(&Kind::Source, "person", &enums) && !is_value(&Kind::Source, "system", &enums)
        );
        assert!(is_value(&Kind::Enum("thing".into()), "t1", &enums));
        assert!(!is_value(&Kind::Enum("thing".into()), "t2", &enums));
        assert!(!is_value(&Kind::Enum("none".into()), "t1", &enums));
    }
}
