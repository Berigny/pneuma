//! Citations by id (contract section 3): design 5's `record://<id>`, with a
//! record's id as CER writes it, `sha256:` and 64 lowercase hex digits.

use std::collections::BTreeSet;

/// What a citation starts with: the scheme, then the id's `sha256:`.
pub const CITATION_PREFIX: &str = "record://sha256:";

/// The hex digits of an id.
const HEX_DIGITS: usize = 64;

/// A rule of what counts as a citation (section 3.1), each a removal seam
/// (foundation 2.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CitationRule {
    /// The 64 digits are lowercase hex, as ids are written: an upper-case
    /// digit is no citation.
    LowercaseHex,
    /// The id ends after its 64th digit: an ASCII letter or digit straight
    /// after it makes the whole no citation.
    EndsAfterTheId,
    /// The scheme starts at `record`: an ASCII letter, digit, `+`, `-` or
    /// `.` straight before it makes another scheme's name, so no citation.
    SchemeStartsHere,
    /// Each id once, at its first citation.
    OnceEach,
}

impl CitationRule {
    /// The four, in the contract's order.
    pub const ALL: [CitationRule; 4] = [
        CitationRule::LowercaseHex,
        CitationRule::EndsAfterTheId,
        CitationRule::SchemeStartsHere,
        CitationRule::OnceEach,
    ];

    /// Its name in the vectors and tables.
    pub fn name(self) -> &'static str {
        match self {
            CitationRule::LowercaseHex => "lowercase-hex",
            CitationRule::EndsAfterTheId => "ends-after-the-id",
            CitationRule::SchemeStartsHere => "scheme-starts-here",
            CitationRule::OnceEach => "once-each",
        }
    }
}

/// The record ids the reply cites (section 3): each `sha256:<64 lowercase
/// hex>` written as `record://sha256:<64 lowercase hex>`, matched exactly,
/// once each, in the order of its first citation. Whether a cited record
/// verifies is the caller's fact.
pub fn citations(reply: &str) -> Vec<String> {
    find(reply, None)
}

/// The citations with one rule left out, the removal seam of foundation
/// 2.5. Without `lowercase-hex`, an id keeps the digits as written.
pub fn citations_without(reply: &str, rule: CitationRule) -> Vec<String> {
    find(reply, Some(rule))
}

/// A byte that can stand in a URI scheme's name (RFC 3986, section 3.1).
fn is_scheme_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.')
}

fn find(reply: &str, skip: Option<CitationRule>) -> Vec<String> {
    let on = |rule: CitationRule| skip != Some(rule);
    let bytes = reply.as_bytes();
    let mut out: Vec<String> = Vec::new();
    // The digits of each id found, so that a reply's distinct citations are
    // checked against an ordered set, not the whole list: a reply is input
    // and may hold many. The order still comes from `out`.
    let mut seen: BTreeSet<&[u8]> = BTreeSet::new();
    for (at, _) in reply.match_indices(CITATION_PREFIX) {
        let before = at.checked_sub(1).and_then(|i| bytes.get(i)).copied();
        if on(CitationRule::SchemeStartsHere) && before.is_some_and(is_scheme_byte) {
            continue;
        }
        let start = at + CITATION_PREFIX.len();
        let end = start + HEX_DIGITS;
        let Some(digits) = bytes.get(start..end) else {
            continue;
        };
        let hex = |b: &u8| {
            if on(CitationRule::LowercaseHex) {
                matches!(b, b'0'..=b'9' | b'a'..=b'f')
            } else {
                b.is_ascii_hexdigit()
            }
        };
        if !digits.iter().all(hex) {
            continue;
        }
        let after = bytes.get(end).copied();
        if on(CitationRule::EndsAfterTheId) && after.is_some_and(|b| b.is_ascii_alphanumeric()) {
            continue;
        }
        if on(CitationRule::OnceEach) && !seen.insert(digits) {
            continue;
        }
        // The digits are ASCII, so `start` and `end` lie on character
        // boundaries.
        out.push(format!("sha256:{}", &reply[start..end]));
    }
    out
}
