//! The lexicon: the internal terms of design section 2, read from the
//! design at run time so the scan can never drift from it
//! (`docs/contracts/scan.md`, section 1).

use std::collections::BTreeSet;
use std::ops::Range;

use crate::ScanError;

/// The design, relative to the repository root.
pub const DESIGN: &str = "docs/design.md";

/// One internal term, and the aliases it begins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Term {
    text: String,
    pieces: Vec<String>,
    tails: Vec<Vec<String>>,
}

impl Term {
    /// The term as section 2 writes it, ranges expanded.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether the term begins a plain alias of the table, as a term `x`
    /// begins an alias `x file`.
    pub fn begins_alias(&self) -> bool {
        !self.tails.is_empty()
    }

    /// For each plain alias the term begins, the alias's remaining words,
    /// lowercased.
    pub fn alias_rests(&self) -> &[Vec<String>] {
        &self.tails
    }

    /// The term's pieces: its text split at spaces, hyphens and underscores.
    pub(crate) fn pieces(&self) -> &[String] {
        &self.pieces
    }

    /// For each plain alias that begins with this term, the alias's
    /// remaining words, lowercased: `["file"]` for `anchor`.
    pub(crate) fn tails(&self) -> &[Vec<String>] {
        &self.tails
    }
}

/// The terms of design section 2's first column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lexicon {
    terms: Vec<Term>,
}

impl Lexicon {
    /// Every term, sorted by text.
    pub fn terms(&self) -> &[Term] {
        &self.terms
    }

    /// The term with this text.
    pub fn term(&self, text: &str) -> Option<&Term> {
        self.terms.iter().find(|t| t.text == text)
    }
}

/// The lexicon of a design: the terms of section 2's table. A design
/// without that section or table, or one whose table yields no term,
/// gives `ScanError::EmptyLexicon`; a row without two cells gives
/// `ScanError::DesignTable`.
pub fn lexicon(design_md: &str) -> Result<Lexicon, ScanError> {
    let Some(section) = section_two(design_md) else {
        return Err(ScanError::EmptyLexicon);
    };
    let first_line = line_of(design_md, section.start);
    let mut rows = design_md[section].lines().enumerate().skip_while(|(_, l)| {
        let cells = cells(l);
        cells.first().map(String::as_str) != Some("Internal term")
            || cells.get(1).map(String::as_str) != Some("Plain alias")
    });
    if rows.next().is_none() {
        return Err(ScanError::EmptyLexicon);
    }
    let mut terms = BTreeSet::new();
    let mut aliases = BTreeSet::new();
    for (i, line) in rows.skip(1) {
        if !line.trim_start().starts_with('|') {
            break;
        }
        let row = cells(line);
        let (Some(term_cell), Some(alias_cell)) = (row.first(), row.get(1)) else {
            return Err(ScanError::DesignTable {
                line: first_line + i as u32,
            });
        };
        terms.extend(items(term_cell));
        aliases.extend(items(alias_cell));
    }
    if terms.is_empty() {
        return Err(ScanError::EmptyLexicon);
    }
    let aliases: Vec<Vec<String>> = aliases.iter().map(|a| lower_words(a)).collect();
    let terms = terms
        .into_iter()
        .map(|text| {
            let pieces = pieces(&text);
            let lower = lower_words(&text);
            let tails = aliases
                .iter()
                .filter(|a| a.len() > lower.len() && a.starts_with(&lower))
                .map(|a| a[lower.len()..].to_vec())
                .collect();
            Term {
                text,
                pieces,
                tails,
            }
        })
        .collect();
    Ok(Lexicon { terms })
}

/// The byte range of design section 2: from its `## 2.` heading to the
/// next `## ` heading, or the end.
pub fn section_two(design_md: &str) -> Option<Range<usize>> {
    let mut at = 0;
    let mut start = None;
    for line in design_md.split_inclusive('\n') {
        if let Some(s) = start {
            if line.starts_with("## ") {
                return Some(s..at);
            }
        } else if line.starts_with("## 2.") {
            start = Some(at);
        }
        at += line.len();
    }
    start.map(|s| s..design_md.len())
}

/// The 1-based line of a byte offset.
pub(crate) fn line_of(text: &str, offset: usize) -> u32 {
    let n = text.as_bytes()[..offset]
        .iter()
        .filter(|&&b| b == b'\n')
        .count();
    u32::try_from(n + 1).unwrap_or(u32::MAX)
}

/// The cells of a Markdown table row, trimmed; none for a line that is not
/// a row.
fn cells(line: &str) -> Vec<String> {
    let line = line.trim();
    let Some(inner) = line.strip_prefix('|') else {
        return Vec::new();
    };
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    inner.split('|').map(|c| c.trim().to_owned()).collect()
}

/// The terms of one cell (`docs/contracts/scan.md`, section 1.2).
fn items(cell: &str) -> Vec<String> {
    let cell = cell.replace('"', "");
    let mut out = Vec::new();
    let mut heads: Vec<String> = Vec::new();
    for group in cell.split(';') {
        let mut outside = String::new();
        let mut inside = Vec::new();
        let mut rest = group;
        while let Some((before, after)) = rest.split_once('(') {
            outside.push_str(before);
            outside.push(',');
            let (within, tail) = after.split_once(')').unwrap_or((after, ""));
            inside.push(within);
            rest = tail;
        }
        outside.push_str(rest);
        let raw = outside
            .split([':', ','])
            .chain(inside.iter().flat_map(|p| p.split(',')))
            .map(|s| {
                let s = s.replace(['(', ')'], " ");
                s.split_whitespace().collect::<Vec<_>>().join(" ")
            })
            .filter(|s| !s.is_empty());
        let mut group_items = Vec::new();
        for item in raw {
            if item.bytes().all(|b| b.is_ascii_digit()) {
                group_items.push(continue_head(&heads, &item));
                continue;
            }
            let mut words = Vec::new();
            for word in item.split(' ') {
                match range(word) {
                    Some(expanded) => group_items.extend(expanded),
                    None => words.push(word),
                }
            }
            if !words.is_empty() {
                group_items.push(words.join(" "));
            }
        }
        if let Some(first) = group_items.first() {
            heads.push(first.clone());
        }
        out.extend(group_items);
    }
    out
}

/// A bare number after a cell's first group, when that group is headed by
/// words and a number, continues the head's words: a bare 7 after a head
/// of "Rank 6" is "Rank 7". A bare number with no such head stands alone.
fn continue_head(heads: &[String], number: &str) -> String {
    let head = heads.first().and_then(|h| {
        let (word, last) = h.rsplit_once(' ')?;
        last.bytes().all(|b| b.is_ascii_digit()).then_some(word)
    });
    match head {
        Some(word) => format!("{word} {number}"),
        None => number.to_owned(),
    }
}

/// A range such as `Q1-Q6`, expanded: one prefix of capital letters, two
/// numbers in order.
fn range(word: &str) -> Option<Vec<String>> {
    fn split(s: &str) -> Option<(&str, u32)> {
        let digits = s.find(|c: char| c.is_ascii_digit())?;
        let (prefix, number) = s.split_at(digits);
        let ok = !prefix.is_empty()
            && prefix.bytes().all(|c| c.is_ascii_uppercase())
            && number.bytes().all(|c| c.is_ascii_digit());
        ok.then(|| number.parse().ok().map(|n| (prefix, n)))?
    }
    let (a, b) = word.split_once('-')?;
    let ((pa, na), (pb, nb)) = (split(a)?, split(b)?);
    (pa == pb && na < nb).then(|| (na..=nb).map(|n| format!("{pa}{n}")).collect())
}

/// A term's pieces: its text split at spaces, hyphens and underscores.
pub(crate) fn pieces(text: &str) -> Vec<String> {
    text.split(is_separator)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Lowercased pieces, for comparing a term with the aliases it begins.
fn lower_words(text: &str) -> Vec<String> {
    pieces(text).iter().map(|w| w.to_lowercase()).collect()
}

/// A character that joins the pieces of a term: a space, a hyphen, an
/// underscore, or any other whitespace in the text.
pub(crate) fn is_separator(c: char) -> bool {
    c == '-' || c == '_' || c.is_whitespace()
}
