//! Reading a rule set's text as TOML 1.0 (`docs/contracts/reason.md`,
//! section 1.1 and reading 27).
//!
//! The `toml` crate reads TOML 1.1, which TOML 1.0 readers such as Python's
//! `tomllib` refuse in part, and readers differ at a few edges of TOML 1.0
//! itself. A text is read only when every reader the contract names would
//! read it alike; otherwise it is `not-toml`. On top of the crate's own
//! parse, [`read`] refuses:
//!
//! - a byte-order mark;
//! - TOML 1.1's forms: a newline, comment or trailing comma inside an inline
//!   table, the escapes `\e` and `\xHH`, and a time without seconds;
//! - a leap second and the year 0, which a TOML 1.0 reader built on a
//!   calendar library cannot hold;
//! - containers nested more than [`MAX_DEPTH`] deep.
//!
//! The crate itself refuses an integer outside signed 64 bits and a float
//! written finite that overflows, which Python's reader takes; the contract
//! refuses them too, and so does the Python reference.

use toml::value::Datetime;
use toml::{Table, Value};

/// The deepest a container may nest, the top-level table counted as 1. A
/// rule set needs 5: the document, an array of tables, a table, a body and
/// an atom.
pub(crate) const MAX_DEPTH: usize = 32;

/// The document's table, or `None` when the text is not TOML 1.0 that every
/// reader reads alike.
pub(crate) fn read(text: &str) -> Option<Table> {
    if text.starts_with('\u{feff}') {
        return None;
    }
    let table: Table = text.parse().ok()?;
    if newer_forms(text.as_bytes()) || !holdable_table(&table, 1) {
        return None;
    }
    Some(table)
}

/// Whether a text the TOML 1.1 reader took uses an inline-table or escape
/// form that TOML 1.0 lacks. The text is valid TOML 1.1, so strings and
/// comments are lexed only to skip them, and brackets always balance.
fn newer_forms(b: &[u8]) -> bool {
    // The open brackets: `[` for arrays and table headers, `{` for inline
    // tables.
    let mut open: Vec<u8> = Vec::new();
    // A comma directly inside an inline table, with only blanks since.
    let mut comma = false;
    // The bytes before this index belong to a comment or string already
    // read. Each byte is visited once, so the lexer always ends.
    let mut resume = 0;
    for (i, &c) in b.iter().enumerate() {
        if i < resume {
            continue;
        }
        let in_inline = open.last() == Some(&b'{');
        match c {
            b'\n' | b'#' if in_inline => return true,
            b'#' => resume = line_end(b, i),
            b'"' | b'\'' => {
                comma = false;
                match string_end(b, i) {
                    Some(end) => resume = end,
                    None => return true,
                }
            }
            b'[' | b'{' => {
                comma = false;
                open.push(c);
            }
            b']' | b'}' => {
                if c == b'}' && comma {
                    return true;
                }
                comma = false;
                open.pop();
            }
            b',' => comma = in_inline,
            b' ' | b'\t' | b'\r' | b'\n' => {}
            _ => comma = false,
        }
    }
    false
}

/// The index of the line feed that ends the line holding `from`, or the
/// text's length.
fn line_end(b: &[u8], from: usize) -> usize {
    b.iter()
        .skip(from)
        .position(|&c| c == b'\n')
        .map_or(b.len(), |n| from + n)
}

/// The index just past the string that starts at `start`, or `None` when a
/// basic string in it holds `\e` or `\x`.
fn string_end(b: &[u8], start: usize) -> Option<usize> {
    let quote = b[start];
    let basic = quote == b'"';
    let multi = b[start..].starts_with(&[quote; 3]);
    let body = start + if multi { 3 } else { 1 };
    let mut resume = body;
    for (i, &c) in b.iter().enumerate().skip(body) {
        if i < resume {
            continue;
        }
        if basic && c == b'\\' {
            if matches!(b.get(i + 1), Some(b'e' | b'x')) {
                return None;
            }
            // The escaped byte is content, a quote or backslash included.
            resume = i + 2;
        } else if c == quote {
            if !multi {
                return Some(i + 1);
            }
            // A run of three to five quotes closes a multi-line string; any
            // quotes before the last three belong to its content. A shorter
            // run is content, read a quote at a time.
            let run = b[i..].iter().take_while(|&&q| q == quote).count();
            if run >= 3 {
                return Some(i + run);
            }
        }
    }
    Some(b.len())
}

fn holdable_table(table: &Table, depth: usize) -> bool {
    depth <= MAX_DEPTH && table.values().all(|v| holdable(v, depth + 1))
}

/// Whether a value nests no deeper than [`MAX_DEPTH`] and holds no date or
/// time that TOML 1.0, read by a calendar library, cannot.
fn holdable(value: &Value, depth: usize) -> bool {
    match value {
        Value::Table(table) => holdable_table(table, depth),
        Value::Array(items) => depth <= MAX_DEPTH && items.iter().all(|v| holdable(v, depth + 1)),
        Value::Datetime(dt) => holdable_datetime(dt),
        _ => true,
    }
}

fn holdable_datetime(dt: &Datetime) -> bool {
    let year_ok = dt.date.is_none_or(|d| d.year >= 1);
    let second_ok = dt.time.is_none_or(|t| t.second.is_some_and(|s| s <= 59));
    year_ok && second_ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toml_1_0_texts_read() {
        for text in [
            "a = { b = 1, c = [\n1,\n2,\n] }\n",
            "a = { b = \"\"\"x\ny\"\"\" }\n",
            "a = [ # a comment in an array\n 1 ]\n",
            "a = \"\\u00e9 \\\\ \\\" \\t\"\nb = 'x\\e'\nc = '''\\x'''\n",
            "a = \"\"\"x\\\n  y\"\"\"\nb = \"\"\"q\"\"\"\"\"\n",
            "# { , }\na = 1 # {\n[t]\n'k\"' = \"}\"\n",
            "a = 1979-05-27T07:32:59Z\nb = 00:00:00\nc = 0001-01-01\n",
            "a = { }\nb = {}\nc = { d = { e = 1 } }\n",
            // A string just before a closing brace, escaped quotes, an `e`
            // or `x` that no backslash escapes, and a comment that ends the
            // text.
            "a = { b = \"x\"}\nc = 1\n",
            "a = \"\\\"{\\\"\"\nb = 1\n",
            "a = \"hex\"\nb = '''e\"\"x'''\n",
            "a = 1 # x",
        ] {
            assert!(read(text).is_some(), "{text:?}");
        }
    }

    #[test]
    fn newer_forms_are_refused() {
        for text in [
            "a = {\n b = 1 }\n",
            "a = { b = 1,\n c = 2 }\n",
            "a = { b = 1, }\n",
            "a = { b = 1 ,  }\n",
            "a = { b = 1 # c\n}\n",
            "a = \"\\e\"\n",
            "a = \"\\x41\"\n",
            "a = \"\"\"\\e\"\"\"\n",
            "\"k\\x41\" = 1\n",
            "a = 07:32\n",
            "a = 1979-05-27T07:32Z\n",
        ] {
            assert!(read(text).is_none(), "{text:?}");
        }
        // A trailing comma after each kind of string and comment: the lexer
        // must find where each one ends.
        for before in [
            "a = 'x'",
            "a = \"x\"",
            "a = \"\\\\\"",
            "a = \"\\t\"",
            "a = \"\"\"x\"\"\"",
            "a = \"\"\"x\"\"\"\"",
            "a = \"\"\"x\"\"y\"\"\"",
            "a = '''x'''",
            "a = '''x''''",
            "a = 1 # c",
            "a = 1 # \"",
        ] {
            let text = format!("{before}\nb = {{ c = 1, }}\n");
            assert!(read(&text).is_none(), "{text:?}");
        }
    }

    #[test]
    fn texts_over_which_readers_part_are_refused() {
        for text in [
            "\u{feff}a = 1\n",
            "a = 23:59:60\n",
            "a = 0000-01-01\n",
            "a = 9223372036854775808\n",
            "a = 9e99999\n",
        ] {
            assert!(read(text).is_none(), "{text:?}");
        }
        assert!(read("a = 9223372036854775807\nb = inf\nc = 1e-400\n").is_some());
    }

    #[test]
    fn nesting_stops_at_the_limit() {
        let nest = |n: usize| format!("a = {}{}\n", "[".repeat(n), "]".repeat(n));
        assert!(read(&nest(MAX_DEPTH - 1)).is_some());
        assert!(read(&nest(MAX_DEPTH)).is_none());
        let keys = |n: usize| format!("a{} = 1\n", ".b".repeat(n));
        assert!(read(&keys(MAX_DEPTH - 1)).is_some());
        assert!(read(&keys(MAX_DEPTH)).is_none());
        let tables = |n: usize| format!("a = {}1{}\n", "{ b = ".repeat(n), " }".repeat(n));
        assert!(read(&tables(MAX_DEPTH - 1)).is_some());
        assert!(read(&tables(MAX_DEPTH)).is_none());
    }
}
