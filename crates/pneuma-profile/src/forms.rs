//! The string forms of the profile (contract sections 2.2, 2.3 and 3.2),
//! written out as plain matchers, each the same language as the reference's
//! pattern in `tools/ref/profile.py`.

use pneuma_evidence::object::is_hash;

use crate::schema::Form;
use crate::SERVICE;

/// The largest integer every JSON reader holds exactly, 2^53 - 1.
pub const MAX_DECIMAL: u64 = 9_007_199_254_740_991;

/// The longest `name`.
const MAX_NAME: usize = 64;
/// The longest `atom-item`.
const MAX_ATOM_ITEM: usize = 128;

/// The value of a decimal string, `0|[1-9][0-9]*` at most 2^53 - 1: no
/// sign, no leading zero, no fraction, no exponent, no space.
pub fn parse_decimal(s: &str) -> Option<u64> {
    if !unbounded_decimal(s) || s.len() > 16 {
        return None;
    }
    s.parse().ok().filter(|&n| n <= MAX_DECIMAL)
}

/// `0|[1-9][0-9]*`, of any length.
fn unbounded_decimal(s: &str) -> bool {
    match s.as_bytes() {
        [b'0'] => true,
        [b'1'..=b'9', rest @ ..] => rest.iter().all(u8::is_ascii_digit),
        _ => false,
    }
}

/// `[0-9a-f]{n}`.
pub(crate) fn lower_hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// `[a-z0-9]+`.
fn alnum(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9'))
}

/// `[a-z][a-z0-9]*` and then `-[a-z0-9]+` any number of times, when
/// `letter` holds; without it the first part may start with a digit.
fn hyphened(s: &str, letter: bool) -> bool {
    s.split('-').all(alnum) && (!letter || s.starts_with(|c: char| c.is_ascii_lowercase()))
}

/// `[a-z][a-z0-9]*([_-][a-z0-9]+)*`, at most 64 characters.
fn name(s: &str) -> bool {
    s.len() <= MAX_NAME
        && s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.split(['_', '-']).all(alnum)
}

/// `pneuma-rules-<name>/<n>`: `pneuma-rules-[a-z0-9]+(-[a-z0-9]+)*/(0|[1-9][0-9]*)`.
pub(crate) fn set_id(s: &str) -> bool {
    match s
        .strip_prefix("pneuma-rules-")
        .and_then(|r| r.split_once('/'))
    {
        Some((n, version)) => hyphened(n, false) && unbounded_decimal(version),
        None => false,
    }
}

/// `<name>/<n>`: `[a-z][a-z0-9]*(-[a-z0-9]+)*/(0|[1-9][0-9]*)`.
fn model_id(s: &str) -> bool {
    match s.split_once('/') {
        Some((n, version)) => hyphened(n, true) && unbounded_decimal(version),
        None => false,
    }
}

/// A block, `0` to `26`, or a slot, `1` to `26`, with no leading zero.
fn small(s: &str, low: u8) -> bool {
    unbounded_decimal(s) && s.len() <= 2 && s.parse::<u8>().is_ok_and(|n| (low..=26).contains(&n))
}

/// `b<0-26>` and up to two `-s<1-26>`.
fn address(s: &str) -> bool {
    let Some(rest) = s.strip_prefix('b') else {
        return false;
    };
    let mut parts = rest.split('-');
    let block = parts.next().is_some_and(|b| small(b, 0));
    let slots: Vec<&str> = parts.collect();
    block
        && slots.len() <= 2
        && slots
            .iter()
            .all(|p| p.strip_prefix('s').is_some_and(|slot| small(slot, 1)))
}

/// `<n>/<d>` in lowest terms, both decimals, `d` at least 1.
fn fraction(s: &str) -> bool {
    let Some((n, d)) = s.split_once('/') else {
        return false;
    };
    match (parse_decimal(n), parse_decimal(d)) {
        (Some(n), Some(d)) if d >= 1 => gcd(n, d) == 1,
        _ => false,
    }
}

/// Euclid's algorithm: fewer than a hundred calls for any two `u64`.
fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// 1 to 128 printable characters other than space, `"` and `\`.
fn atom_item(s: &str) -> bool {
    (1..=MAX_ATOM_ITEM).contains(&s.len())
        && s.bytes()
            .all(|b| matches!(b, b'!' | b'#'..=b'[' | b']'..=b'~'))
}

impl Form {
    /// Whether a string is in this form. A decimal is checked by
    /// [`parse_decimal`], since it has its own problem code.
    pub(crate) fn holds(self, s: &str) -> bool {
        match self {
            Form::Decimal => parse_decimal(s).is_some(),
            Form::Record | Form::Hash => is_hash(s),
            Form::Key => lower_hex(s, 32),
            Form::Keyed => lower_hex(s, 64),
            Form::Address => address(s),
            Form::SetId => set_id(s),
            Form::Name => name(s),
            Form::ModelId => model_id(s),
            Form::Fraction => fraction(s),
            Form::AtomItem => atom_item(s),
        }
    }
}

/// Two record ids joined by `,`, the lower by bytes first.
pub(crate) fn pair(s: &str) -> bool {
    match s.split_once(',') {
        Some((a, b)) => is_hash(a) && is_hash(b) && a < b,
        None => false,
    }
}

/// `human:<32 hex>`.
pub(crate) fn human_id(s: &str) -> bool {
    s.strip_prefix("human:").is_some_and(|h| lower_hex(h, 32))
}

/// `agent:<32 hex>`.
pub(crate) fn agent_id(s: &str) -> bool {
    s.strip_prefix("agent:").is_some_and(|h| lower_hex(h, 32))
}

/// Exactly `service:pneuma-ingester`.
pub(crate) fn service_id(s: &str) -> bool {
    s == SERVICE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimals_are_bounded_and_have_one_spelling() {
        for good in ["0", "1", "10", "9007199254740991"] {
            assert!(parse_decimal(good).is_some(), "{good}");
        }
        for bad in [
            "",
            "00",
            "07",
            "-1",
            "+1",
            "1.0",
            " 1",
            "1 ",
            "1e3",
            "9007199254740992",
            "18446744073709551616",
            "99999999999999999",
        ] {
            assert_eq!(parse_decimal(bad), None, "{bad}");
        }
    }

    #[test]
    fn names_and_ids() {
        assert!(name("a") && name("a1_b-c") && name(&"a".repeat(64)));
        for bad in ["", "1a", "A", "a_", "a__b", "-a", &"a".repeat(65), "a b"] {
            assert!(!name(bad), "{bad}");
        }
        assert!(set_id("pneuma-rules-decay/0") && set_id("pneuma-rules-a-1/12"));
        for bad in [
            "pneuma-rules-/0",
            "pneuma-rules-decay",
            "pneuma-rules-decay/01",
            "pneuma-rules-de_cay/0",
            "pneuma-rules-decay-/0",
            "rules-decay/0",
        ] {
            assert!(!set_id(bad), "{bad}");
        }
        assert!(model_id("test-model/0") && model_id("m2/30"));
        for bad in ["1m/0", "m", "m/", "m/00", "m_x/1", "/1"] {
            assert!(!model_id(bad), "{bad}");
        }
    }

    #[test]
    fn addresses() {
        for good in ["b0", "b26", "b9-s1", "b12-s26-s3", "b1-s10"] {
            assert!(address(good), "{good}");
        }
        for bad in [
            "b",
            "b27",
            "b01",
            "b-s1",
            "b1-s0",
            "b1-s27",
            "b1-s1-s1-s1",
            "b1-x1",
            "b1-s",
            "s1",
            "b1-s01",
            "b100",
        ] {
            assert!(!address(bad), "{bad}");
        }
    }

    #[test]
    fn fractions_are_in_lowest_terms() {
        for good in ["0/1", "1/1", "1/27", "8/27", "2/9"] {
            assert!(fraction(good), "{good}");
        }
        for bad in [
            "0/2",
            "2/4",
            "1/0",
            "3",
            "1/02",
            "01/2",
            "-1/2",
            "1/9007199254740992",
        ] {
            assert!(!fraction(bad), "{bad}");
        }
        assert_eq!(gcd(12, 18), 6);
    }

    #[test]
    fn atom_items_and_actors() {
        assert!(atom_item("!") && atom_item("~") && atom_item(&"x".repeat(128)));
        for bad in [
            "",
            " ",
            "a b",
            "\"",
            "\\",
            &"x".repeat(129),
            "\u{7f}",
            "\u{e9}",
        ] {
            assert!(!atom_item(bad), "{bad:?}");
        }
        let hex = "0123456789abcdef0123456789abcdef";
        assert!(human_id(&format!("human:{hex}")) && !human_id(&format!("agent:{hex}")));
        assert!(agent_id(&format!("agent:{hex}")) && !agent_id(&format!("human:{hex}")));
        assert!(!human_id(&format!("human:{}", &hex[1..])));
        assert!(!lower_hex(&hex.to_uppercase(), 32) && !lower_hex("0g", 2));
        assert!(service_id("service:pneuma-ingester") && !service_id("service:other"));
        let (a, b) = (
            format!("sha256:{}", "1".repeat(64)),
            format!("sha256:{}", "2".repeat(64)),
        );
        assert!(pair(&format!("{a},{b}")));
        assert!(!pair(&format!("{b},{a}")) && !pair(&format!("{a},{a}")) && !pair(&a));
    }
}
