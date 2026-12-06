//! The delete guard (`docs/contracts/scan.md`, section 12): only the
//! vault's erasure module and its orphan sweep remove files. Elsewhere,
//! outside tests, a removal call carries `DELETE-OK(<reason>)` on its line.

use std::ops::Range;

use crate::lexicon::line_of;
use crate::rust::{matching, rust_tokens, Token};
use crate::{finding, Finding};

/// The calls that remove a file or a folder: std's, and those of crates
/// that mirror its names.
pub const REMOVALS: [&str; 3] = ["remove_file", "remove_dir", "remove_dir_all"];

/// The modules that own removal (foundation 3.3, `pneuma-vault`): the
/// erasure module and the start-up sweep of orphan blobs, each as a file
/// or a folder of the same name.
pub const OWNERS: [&str; 2] = [
    "crates/pneuma-vault/src/erasure",
    "crates/pneuma-vault/src/sweep",
];

/// The mark that lets a removal stand outside its owners.
pub const MARK: &str = "DELETE-OK(";

/// Whether the Rust file at `path` is a test, a bench, or one of the
/// modules that own removal: the guard does not read it.
pub fn exempt(path: &str) -> bool {
    let owner = OWNERS.iter().any(|o| {
        path.strip_prefix(o)
            .is_some_and(|rest| rest == ".rs" || rest.starts_with('/'))
    });
    owner
        || path
            .split('/')
            .any(|part| part == "tests" || part == "benches")
}

/// Whether `line` carries the mark with a reason that is not blank.
fn marked(line: &str) -> bool {
    line.match_indices(MARK).any(|(at, _)| {
        let rest = &line[at + MARK.len()..];
        rest.find(')')
            .is_some_and(|close| !rest[..close].trim().is_empty())
    })
}

/// The findings of the Rust file at `path` holding `text`: every removal
/// call outside comments, strings and test items whose line does not carry
/// the mark with a reason, whole before the call or after it. Tests,
/// benches and the modules that own removal give none.
pub fn deletes(path: &str, text: &str) -> Vec<Finding> {
    if !path.ends_with(".rs") || exempt(path) {
        return Vec::new();
    }
    let tokens = rust_tokens(text);
    let tests = test_items(&tokens, text);
    let mut out = Vec::new();
    for t in &tokens {
        let Some(name) = t.ident(text).filter(|n| REMOVALS.contains(n)) else {
            continue;
        };
        if tests.iter().any(|r| r.contains(&t.span.start)) {
            continue;
        }
        // The line before the call and from it: a mark stands whole in one.
        let before = text[..t.span.start].rsplit('\n').next().unwrap_or("");
        let after = text[t.span.start..].split('\n').next().unwrap_or("");
        if !marked(before) && !marked(after) {
            let line = line_of(text, t.span.start);
            out.push(finding(path, line, &format!("{name} without DELETE-OK")));
        }
    }
    out
}

/// The byte ranges of test items: each item under `#[cfg(test)]` or
/// `#[test]`, from its attribute to the end of its body or its `;`; and,
/// after an inner `#![cfg(test)]`, the rest of the file.
fn test_items(tokens: &[Token], text: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    for (k, t) in tokens.iter().enumerate() {
        if !t.is(text, "#") {
            continue;
        }
        let inner = tokens.get(k + 1).is_some_and(|t| t.is(text, "!"));
        let open = k + 1 + usize::from(inner);
        if !tokens.get(open).is_some_and(|t| t.is(text, "[")) {
            continue;
        }
        let close = matching(tokens, text, open);
        let words: Vec<&str> = tokens[open + 1..close.max(open + 1)]
            .iter()
            .map(|t| &text[t.span.clone()])
            .collect();
        if !matches!(words.as_slice(), ["test"] | ["cfg", "(", "test", ")"]) {
            continue;
        }
        if inner {
            out.push(t.span.start..text.len());
            continue;
        }
        let end = item_end(tokens, text, close + 1);
        out.push(t.span.start..end);
    }
    out
}

/// The byte offset where the item whose tokens start at `from` ends: after
/// the brace that closes its body, or its `;`, whichever comes first
/// outside brackets; the end of the text if neither does.
fn item_end(tokens: &[Token], text: &str, from: usize) -> usize {
    let mut depth = 0i32;
    for (k, t) in tokens.iter().enumerate().skip(from) {
        match t.ident(text).is_none().then(|| &text[t.span.clone()]) {
            Some("(" | "[") => depth += 1,
            Some(")" | "]") => depth -= 1,
            Some(";") if depth <= 0 => return t.span.end,
            Some("{") if depth <= 0 => return tokens[matching(tokens, text, k)].span.end,
            _ => {}
        }
    }
    text.len()
}
