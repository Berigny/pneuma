//! Terms and term ids (contract, section 1): term normaliser v1 over the
//! text view, and the keyed id each term gets in its own keyspace, never a
//! prime (design 3, "Words are never primes").

use std::fmt;

use hmac::{Hmac, KeyInit, Mac};
use pneuma_match::{text_view, words, Form};
use pneuma_vault::Key;
use sha2::Sha256;

/// Term normaliser v1's version (foundation 12, question 10).
pub const NORMALISER: &str = "pneuma-terms/1";

/// The label that opens a term id's message (profile contract, section
/// 10).
pub const TERM_LABEL: &str = "pneuma-term/1";

/// A term id's length in bytes: the first half of an HMAC-SHA256.
pub const TERM_ID_LEN: usize = 16;

/// Term normaliser v1 over a text: its UAX #29 words at Unicode 17.0.0
/// (`pneuma_match::words`), each lowercased by std's tables, in order and
/// with repeats. No NFC or NFD, and no other change (section 1.1).
pub fn terms(text: &str) -> Vec<String> {
    words(text)
        .map(|w| text[w.start..w.end].to_lowercase())
        .collect()
}

/// The terms of a record's parts: term normaliser v1 over their text view,
/// so a JSON tool payload gives its string values and never its keys or
/// numbers (section 1.2).
pub fn record_terms(parts: &[(Form, &str)]) -> Vec<String> {
    terms(&text_view(parts))
}

/// A term's id: the first 16 bytes of HMAC-SHA256 under the vault's term
/// key of the label, a zero byte and the term's UTF-8 bytes (section 1.3).
/// It has no integer form.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TermId([u8; TERM_ID_LEN]);

impl TermId {
    /// The id of `term` under `key`.
    pub fn of(key: &Key, term: &str) -> TermId {
        // HMAC takes a key of any length, so this never refuses one.
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key.as_bytes())
            .unwrap_or_else(|_| unreachable!("HMAC takes any key length"));
        mac.update(TERM_LABEL.as_bytes());
        mac.update(&[0]);
        mac.update(term.as_bytes());
        let full: [u8; 32] = mac.finalize().into_bytes().into();
        let mut out = [0; TERM_ID_LEN];
        out.copy_from_slice(&full[..TERM_ID_LEN]);
        TermId(out)
    }

    /// The id's bytes.
    pub fn as_bytes(&self) -> &[u8; TERM_ID_LEN] {
        &self.0
    }

    /// The id as 32 lowercase hex digits.
    pub fn to_hex(&self) -> String {
        self.0.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Read the canonical lowercase hex of a term id.
    pub(crate) fn from_hex(hex: &str) -> Option<Self> {
        fn nibble(b: u8) -> Option<u8> {
            match b {
                b'0'..=b'9' => Some(b - b'0'),
                b'a'..=b'f' => Some(b - b'a' + 10),
                _ => None,
            }
        }
        if hex.len() != TERM_ID_LEN * 2 {
            return None;
        }
        let mut bytes = [0; TERM_ID_LEN];
        let (pairs, _) = hex.as_bytes().as_chunks::<2>();
        for (out, pair) in bytes.iter_mut().zip(pairs) {
            *out = (nibble(pair[0])? << 4) + nibble(pair[1])?;
        }
        Some(Self(bytes))
    }
}

/// A term id is formatted as its hex, which names no word.
impl fmt::Debug for TermId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TermId({})", self.to_hex())
    }
}
