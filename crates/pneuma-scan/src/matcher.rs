//! Finding terms in text: boundaries, separators, the aliases that follow a
//! term, and the code spans the scan leaves alone (`docs/contracts/scan.md`,
//! section 2).

use std::collections::BTreeMap;
use std::ops::Range;

use crate::lexicon::{is_separator, Lexicon, Term};

/// One place a term occurs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Hit<'a> {
    pub term: &'a Term,
    pub span: Range<usize>,
}

/// Finds the terms of a lexicon, longest first.
#[derive(Clone, Debug)]
pub(crate) struct Matcher {
    by_first: BTreeMap<char, Vec<Term>>,
}

impl Matcher {
    pub fn new(lexicon: &Lexicon) -> Matcher {
        let mut by_first: BTreeMap<char, Vec<Term>> = BTreeMap::new();
        for term in lexicon.terms() {
            if let Some(c) = term.text().chars().next() {
                by_first.entry(c).or_default().push(term.clone());
            }
        }
        for terms in by_first.values_mut() {
            terms.sort_by_key(|t| std::cmp::Reverse(t.text().len()));
        }
        Matcher { by_first }
    }

    /// Every hit in `text`, in order and never overlapping: at each place
    /// a term may start, the longest term that matches there. A term
    /// followed by the rest of an alias it begins is no hit.
    pub fn hits(&self, text: &str) -> Vec<Hit<'_>> {
        let mut out = Vec::new();
        // Where the last hit ended: no hit starts inside one.
        let mut free = 0;
        let mut prev: Option<char> = None;
        for (i, c) in text.char_indices() {
            if i >= free {
                let found = self.by_first.get(&c).and_then(|terms| {
                    terms
                        .iter()
                        .find_map(|t| match_at(t, text, i, prev).map(|end| (t, end)))
                });
                if let Some((term, end)) = found {
                    if !alias_follows(term, text, end) {
                        out.push(Hit { term, span: i..end });
                    }
                    free = end;
                }
            }
            prev = Some(c);
        }
        out
    }
}

/// A character inside a word: a letter or a digit.
fn is_word(c: char) -> bool {
    c.is_alphanumeric()
}

/// Where a term may start: after no character, after one outside a word,
/// or, for a capitalised word such as a step name, after a lowercase letter
/// (`newWidget` holds a term `Widget`). A term in capitals and digits, such as a range's member,
/// needs a character outside a word, so `0xE9` holds no term.
fn starts_ok(term: &str, prev: Option<char>) -> bool {
    let mut chars = term.chars();
    let capitalised = chars.next().is_some_and(char::is_uppercase)
        && chars.next().is_some_and(char::is_lowercase);
    match prev {
        None => true,
        Some(p) => !is_word(p) || (capitalised && p.is_lowercase()),
    }
}

/// Where a term may end: before no character, before one outside a word,
/// or, for a term that ends in a lowercase letter, before a capital
/// (`anchorFile`).
fn ends_ok(last: char, next: Option<char>) -> bool {
    match next {
        None => true,
        Some(n) => !is_word(n) || (last.is_lowercase() && n.is_uppercase()),
    }
}

/// The end of `term` if it matches at `at`: its pieces in order, the same
/// case, joined by one or more separators, on boundaries at both ends.
fn match_at(term: &Term, text: &str, at: usize, prev: Option<char>) -> Option<usize> {
    let last = term.text().chars().next_back()?;
    if !starts_ok(term.text(), prev) {
        return None;
    }
    let mut i = at;
    for (n, piece) in term.pieces().iter().enumerate() {
        if n > 0 {
            let gap = separators(text, i);
            if gap == 0 {
                return None;
            }
            i += gap;
        }
        if !text[i..].starts_with(piece.as_str()) {
            return None;
        }
        i += piece.len();
    }
    ends_ok(last, text[i..].chars().next()).then_some(i)
}

/// The length in bytes of the run of separators at `at`.
fn separators(text: &str, at: usize) -> usize {
    text[at..]
        .chars()
        .take_while(|&c| is_separator(c))
        .map(char::len_utf8)
        .sum()
}

/// Whether the rest of an alias that `term` begins follows its end: each
/// remaining word after separators, or after none where the word starts
/// with a capital (`anchorFile`), compared without case. The last word may
/// go on, as in a plural.
fn alias_follows(term: &Term, text: &str, end: usize) -> bool {
    term.tails().iter().any(|tail| {
        let mut i = end;
        for (n, word) in tail.iter().enumerate() {
            let gap = separators(text, i);
            if gap == 0 && !text[i..].chars().next().is_some_and(char::is_uppercase) {
                return false;
            }
            i += gap;
            let Some(candidate) = text.get(i..i + word.len()) else {
                return false;
            };
            if !candidate.eq_ignore_ascii_case(word) {
                return false;
            }
            i += word.len();
            let last_char = word.chars().next_back().unwrap_or(' ');
            if n + 1 < tail.len() && !ends_ok(last_char, text[i..].chars().next()) {
                return false;
            }
        }
        true
    })
}

/// Whether a code span's text names a file or an id, as design section 2
/// exempts spans that name DSS or CER files and ids: it holds a `/` (a path
/// or a versioned id), a `::` (a Rust path), a `.` after a letter or digit
/// and before a letter (a file's extension or a dotted id), or a `:` before
/// a digit (a line).
pub(crate) fn names_a_file_or_id(span: &str) -> bool {
    let chars: Vec<char> = span.chars().collect();
    let at = |k: usize, test: fn(&char) -> bool| chars.get(k).is_some_and(test);
    span.contains('/')
        || span.contains("::")
        || (0..chars.len()).any(|k| {
            (chars[k] == '.'
                && k > 0
                && at(k - 1, |c| c.is_alphanumeric())
                && at(k + 1, |c| c.is_alphabetic()))
                || (chars[k] == ':' && at(k + 1, char::is_ascii_digit))
        })
}

/// `text` with every code span that names a file or an id blanked to
/// spaces, so byte offsets and lines stay where they were. A span is a run
/// of backticks closed by the next run of the same length on the same
/// line; a run with no closing run is text. A span that names neither, such
/// as a bare word, is read like the text around it.
pub(crate) fn mask_code_spans(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        // Each run of backticks: its start and length.
        let mut runs: Vec<(usize, usize)> = Vec::new();
        for (i, c) in line.char_indices() {
            if c == '`' {
                match runs.last_mut() {
                    Some((start, n)) if *start + *n == i => *n += 1,
                    _ => runs.push((i, 1)),
                }
            }
        }
        // How far the output holds the line, and where the last span ended:
        // no span opens inside another.
        let (mut copied, mut taken) = (0, 0);
        for (k, &(start, n)) in runs.iter().enumerate() {
            if start < taken {
                continue;
            }
            if let Some(&(close, m)) = runs[k + 1..].iter().find(|&&(_, m)| m == n) {
                if names_a_file_or_id(&line[start + n..close]) {
                    out.push_str(&line[copied..start]);
                    blank(&mut out, &line[start..close + m]);
                    copied = close + m;
                }
                taken = close + m;
            }
        }
        out.push_str(&line[copied..]);
    }
    out
}

/// Spaces in place of `masked`, keeping its line breaks and byte length.
pub(crate) fn blank(out: &mut String, masked: &str) {
    for c in masked.chars() {
        if c == '\n' {
            out.push('\n');
        } else {
            out.extend(std::iter::repeat_n(' ', c.len_utf8()));
        }
    }
}
