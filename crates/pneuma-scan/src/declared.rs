//! The names a file declares: where an ordinary word is refused
//! (`docs/contracts/scan.md`, section 3). Markdown headings; Rust items,
//! fields and variants; TOML and JSON keys. Each reader is forgiving:
//! text it cannot read declares nothing more.

use std::ops::Range;

use toml::de::{DeTable, DeValue};

use crate::rust::{matching, rust_tokens, Token};

/// The byte ranges of the names that `text`, at `path`, declares.
pub(crate) fn spans(path: &str, text: &str) -> Vec<Range<usize>> {
    let ext = path.rsplit_once('.').map_or("", |(_, e)| e);
    match ext {
        "md" => headings(text),
        "rs" => rust(text),
        "toml" => toml_keys(text),
        "json" => json_keys(text),
        _ => Vec::new(),
    }
}

/// Markdown: every ATX heading's text, outside fenced code blocks.
fn headings(text: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut fence: Option<(u8, usize)> = None;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let indent = line.len() - line.trim_start_matches(' ').len();
        let body = &line[indent..];
        let marker = body.bytes().next().filter(|&b| b == b'`' || b == b'~');
        let run = marker.map_or(0, |m| body.bytes().take_while(|&b| b == m).count());
        match (fence, marker) {
            (Some((m, n)), Some(b)) if indent < 4 && b == m && run >= n => fence = None,
            (None, Some(b)) if indent < 4 && run >= 3 => fence = Some((b, run)),
            (None, _) if indent < 4 => {
                let hashes = body.bytes().take_while(|&b| b == b'#').count();
                let after = body.as_bytes().get(hashes).copied();
                if (1..=6).contains(&hashes) && after.is_none_or(|b| b.is_ascii_whitespace()) {
                    out.push(at + indent + hashes..at + line.trim_end().len());
                }
            }
            _ => {}
        }
        at += line.len();
    }
    out
}

/// JSON: every string that a colon follows. An unclosed string runs to
/// the end.
fn json_keys(text: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut chars = text.char_indices();
    while let Some((open, c)) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut close = text.len();
        while let Some((i, c)) = chars.next() {
            match c {
                '\\' => {
                    chars.next();
                }
                '"' => {
                    close = i;
                    break;
                }
                _ => {}
            }
        }
        let after = text.get(close + 1..).unwrap_or("");
        if after.trim_start().starts_with(':') {
            out.push(open + 1..close);
        }
    }
    out
}

/// TOML: every key, in table headers, key-value pairs and inline tables
/// at any depth, as the `toml` crate reads them. A document with errors
/// gives the keys its parser recovers. A key named again, as by a second
/// header of the same table, is declared where the parser first met it.
fn toml_keys(text: &str) -> Vec<Range<usize>> {
    let (document, _errors) = DeTable::parse_recoverable(text);
    let mut out = Vec::new();
    table_keys(document.get_ref(), &mut out);
    out.sort_by_key(|r| (r.start, r.end));
    out
}

fn table_keys(table: &DeTable<'_>, out: &mut Vec<Range<usize>>) {
    for (key, value) in table.iter() {
        // A key the parser invents while recovering spans no text.
        if !key.span().is_empty() {
            out.push(key.span());
        }
        value_keys(value.get_ref(), out);
    }
}

fn value_keys(value: &DeValue<'_>, out: &mut Vec<Range<usize>>) {
    match value {
        DeValue::Table(table) => table_keys(table, out),
        DeValue::Array(array) => {
            for item in array.iter() {
                value_keys(item.get_ref(), out);
            }
        }
        _ => {}
    }
}

/// Rust: the name of every item (`fn`, `struct`, `enum`, `union`, `trait`,
/// `type`, `mod`, `const`, `static`, `macro_rules!`), every named field of
/// a struct, union or variant, and every variant.
fn rust(text: &str) -> Vec<Range<usize>> {
    let tokens = rust_tokens(text);
    let mut out = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        let next = tokens.get(i + 1);
        match token.ident(text) {
            Some("fn" | "trait" | "type" | "mod" | "const" | "static") => {
                let mut j = i + 1;
                if tokens.get(j).and_then(|t| t.ident(text)) == Some("mut") {
                    j += 1;
                }
                if let Some(name) = tokens.get(j).filter(|t| t.is_name(text)) {
                    out.push(name.span.clone());
                }
            }
            Some("macro_rules") if next.is_some_and(|t| t.is(text, "!")) => {
                if let Some(name) = tokens.get(i + 2).filter(|t| t.is_name(text)) {
                    out.push(name.span.clone());
                }
            }
            Some(kind @ ("struct" | "union" | "enum")) => {
                if let Some(name) = next.filter(|t| t.is_name(text)) {
                    out.push(name.span.clone());
                    if let Some(open) = body_open(&tokens, text, i + 2) {
                        let close = matching(&tokens, text, open);
                        let body = &tokens[open + 1..close];
                        if kind == "enum" {
                            variants(body, text, &mut out);
                        } else {
                            fields(body, text, &mut out);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// The token index of the `{` that opens the body of the struct, union or
/// enum whose header starts at `from`, if it has a braced body: the first
/// `{` outside angle brackets and parentheses, before any `;` or `(`.
fn body_open(tokens: &[Token], text: &str, from: usize) -> Option<usize> {
    let mut angle = 0i32;
    for (k, t) in tokens.iter().enumerate().skip(from) {
        if t.ident {
            continue;
        }
        match &text[t.span.clone()] {
            "<" => angle += 1,
            // `from` is past the item's keyword and name, so `k - 1` is a
            // token of the header.
            ">" if !tokens[k - 1].is(text, "-") => angle -= 1,
            "{" if angle <= 0 => return Some(k),
            ";" | "(" if angle <= 0 => return None,
            _ => {}
        }
    }
    None
}

/// The members of a braced body, split at commas outside brackets. A
/// comma inside a field type's angle brackets splits too; what follows it
/// is a type, which `fields` never reads as a name.
fn members<'t>(body: &'t [Token], text: &str) -> Vec<&'t [Token]> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (k, t) in body.iter().enumerate() {
        match t.ident(text).is_none().then(|| &text[t.span.clone()]) {
            Some("{" | "(" | "[") => depth += 1,
            Some("}" | ")" | "]") => depth -= 1,
            Some(",") if depth <= 0 => {
                out.push(&body[start..k]);
                start = k + 1;
            }
            _ => {}
        }
    }
    out.push(&body[start..]);
    out
}

/// A member with its attributes and visibility skipped.
fn bare<'t>(mut m: &'t [Token], text: &str) -> &'t [Token] {
    loop {
        if m.first().is_some_and(|t| t.is(text, "#")) {
            let open = usize::from(m.get(1).is_some_and(|t| t.is(text, "!"))) + 1;
            if m.get(open).is_some_and(|t| t.is(text, "[")) {
                let close = matching(m, text, open);
                m = &m[(close + 1).min(m.len())..];
                continue;
            }
        }
        if m.first().and_then(|t| t.ident(text)) == Some("pub") {
            m = &m[1..];
            if m.first().is_some_and(|t| t.is(text, "(")) {
                let close = matching(m, text, 0);
                m = &m[(close + 1).min(m.len())..];
            }
            continue;
        }
        return m;
    }
}

/// Named fields: the identifier before each member's colon.
fn fields(body: &[Token], text: &str, out: &mut Vec<Range<usize>>) {
    for m in members(body, text) {
        let m = bare(m, text);
        if let (Some(name), Some(colon)) = (m.first(), m.get(1)) {
            if name.ident && colon.is(text, ":") && !m.get(2).is_some_and(|t| t.is(text, ":")) {
                out.push(name.span.clone());
            }
        }
    }
}

/// Variants: the identifier that starts each member, and the fields of a
/// braced variant.
fn variants(body: &[Token], text: &str, out: &mut Vec<Range<usize>>) {
    for m in members(body, text) {
        let m = bare(m, text);
        let Some(name) = m.first().filter(|t| t.ident) else {
            continue;
        };
        out.push(name.span.clone());
        if m.get(1).is_some_and(|t| t.is(text, "{")) {
            let close = matching(m, text, 1);
            fields(&m[2..close.max(2)], text, out);
        }
    }
}
