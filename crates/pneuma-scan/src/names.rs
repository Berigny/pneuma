//! The model-name scan: every word, the start of each word up to each
//! place its pieces meet, and every pair of adjacent words, lowercased and
//! hashed, against `scan/names.toml` (`docs/contracts/scan.md`, section 5).
//! The repository holds only the hashes.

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

/// One word of a text: where it starts and ends.
struct Word {
    at: usize,
    end: usize,
}

/// The words of `text`: runs of letters and digits.
fn words(text: &str) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices() {
        match (c.is_alphanumeric(), start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                out.push(Word { at: s, end: i });
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        out.push(Word {
            at: s,
            end: text.len(),
        });
    }
    out
}

/// Whether the text between two words leaves them adjacent: spaces, tabs,
/// hyphens and underscores, and at most one line break, after which the
/// next line's indentation and comment or quote markers (`/`, `#`, `>`,
/// `*`, `!`) may come before the second word. A blank line or any other
/// punctuation separates.
fn adjacent(gap: &str) -> bool {
    let mut broken = false;
    for c in gap.chars() {
        match c {
            ' ' | '\t' | '-' | '_' | '\r' => {}
            '\n' if !broken => broken = true,
            '/' | '#' | '>' | '*' | '!' if broken => {}
            _ => return false,
        }
    }
    true
}

/// Where a word's pieces meet: between a letter and a digit, at a camel
/// hump (a lowercase letter, then a capital), and before the last capital
/// of a run of capitals that a lowercase letter follows (`ABCDef`).
fn boundaries(word: &str) -> Vec<usize> {
    let chars: Vec<(usize, char)> = word.char_indices().collect();
    let mut out = Vec::new();
    for (k, pair) in chars.windows(2).enumerate() {
        let ((_, a), (at, b)) = (pair[0], pair[1]);
        let next = chars.get(k + 2).map(|&(_, c)| c);
        let digit_edge = a.is_numeric() != b.is_numeric();
        let hump = a.is_lowercase() && b.is_uppercase();
        let acronym = a.is_uppercase() && b.is_uppercase() && next.is_some_and(char::is_lowercase);
        if digit_edge || hump || acronym {
            out.push(at);
        }
    }
    out
}

/// What a word is looked up as, lowercased: the whole word, and its start
/// up to each place its pieces meet, so a name keeps its digest with a
/// version or another word fused after it (`Name3`, `Name2`, `NameCoder`).
fn forms(word: &str) -> Vec<String> {
    let mut out: Vec<String> = boundaries(word)
        .into_iter()
        .map(|b| word[..b].to_lowercase())
        .collect();
    out.push(word.to_lowercase());
    out
}

/// A finding for each word, or start of a word, and each pair of adjacent
/// words joined by one space, whose digest `names` lists. A pair is
/// reported at its first word's line.
pub fn scan(names: &Names, path: &str, text: &str) -> Vec<Finding> {
    let words = words(text);
    let mut out = Vec::new();
    for (k, word) in words.iter().enumerate() {
        let here = &text[word.at..word.end];
        let mut candidates: Vec<[u8; 32]> = forms(here).iter().map(|f| digest(f)).collect();
        if let Some(next) = words.get(k + 1).filter(|n| adjacent(&text[word.end..n.at])) {
            let there = &text[next.at..next.end];
            candidates.push(digest(&format!(
                "{} {}",
                here.to_lowercase(),
                there.to_lowercase()
            )));
        }
        candidates.sort_unstable();
        candidates.dedup();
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
