//! Lowercase hex, for blob ids and idempotency keys.

const DIGITS: &[u8; 16] = b"0123456789abcdef";

/// Lowercase hex of the bytes.
pub(crate) fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(char::from(DIGITS[usize::from(b >> 4)]));
        out.push(char::from(DIGITS[usize::from(b & 15)]));
    }
    out
}

fn digit(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    }
}

/// The N bytes that 2N lowercase hex digits spell.
pub(crate) fn decode_array<const N: usize>(text: &str) -> Option<[u8; N]> {
    let (pairs, rest) = text.as_bytes().as_chunks::<2>();
    if pairs.len() != N || !rest.is_empty() {
        return None;
    }
    let mut out = [0; N];
    for (slot, pair) in out.iter_mut().zip(pairs) {
        *slot = 16 * digit(pair[0])? + digit(pair[1])?;
    }
    Some(out)
}
