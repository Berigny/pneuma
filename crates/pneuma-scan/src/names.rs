//! The model-name scan: every word, and every pair of adjacent words,
//! lowercased and hashed, against `scan/names.toml` (`docs/contracts/scan.md`,
//! section 5). The repository holds only the hashes.

use sha2::{Digest, Sha256};

use crate::lexicon::line_of;
use crate::lists::Names;
use crate::Finding;

/// What a model-name finding says: never the name, only the digest's start,
/// so a reader can find the entry.
fn what(digest: &[u8; 32]) -> String {
    let hex: String = digest[..6].iter().map(|b| format!("{b:02x}")).collect();
    format!("model name {hex}")
}

/// The SHA-256 of a lowercased word or pair, as `scan/names.toml` holds it.
pub fn digest(lowercased: &str) -> [u8; 32] {
    Sha256::digest(lowercased.as_bytes()).into()
}

/// One word of a text: its offset, its lowercased text, and whether the
/// next word is adjacent to it.
struct Word {
    at: usize,
    lower: String,
    joined: bool,
}

/// The words of `text`: runs of letters and digits. Two words are adjacent
/// when only spaces, tabs, hyphens and underscores separate them, so a pair
/// never spans a line or a sentence.
fn words(text: &str) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    let mut start = None;
    let mut gap_ok = false;
    for (i, c) in text.char_indices() {
        match (c.is_alphanumeric(), start) {
            (true, None) => {
                if let Some(prev) = out.last_mut() {
                    prev.joined = gap_ok;
                }
                start = Some(i);
            }
            (false, Some(s)) => {
                out.push(Word {
                    at: s,
                    lower: text[s..i].to_lowercase(),
                    joined: false,
                });
                start = None;
                gap_ok = matches!(c, ' ' | '\t' | '-' | '_');
            }
            (false, None) => gap_ok &= matches!(c, ' ' | '\t' | '-' | '_'),
            (true, Some(_)) => {}
        }
    }
    if let Some(s) = start {
        out.push(Word {
            at: s,
            lower: text[s..].to_lowercase(),
            joined: false,
        });
    }
    out
}

/// A finding for each word, and each pair of adjacent words joined by one
/// space, whose digest `names` lists. A pair is reported at its first
/// word's line.
pub fn scan(names: &Names, path: &str, text: &str) -> Vec<Finding> {
    let words = words(text);
    let mut out = Vec::new();
    for (k, word) in words.iter().enumerate() {
        let mut candidates = vec![digest(&word.lower)];
        if let Some(next) = words.get(k + 1).filter(|_| word.joined) {
            candidates.push(digest(&format!("{} {}", word.lower, next.lower)));
        }
        for d in candidates.iter().filter(|d| names.contains(d)) {
            out.push(Finding {
                path: path.to_owned(),
                line: line_of(text, word.at),
                what: what(d),
            });
        }
    }
    out
}
