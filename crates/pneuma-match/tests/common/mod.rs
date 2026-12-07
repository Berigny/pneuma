//! Shared by the crate's tests: the vector files of `spikes/vectors/match/`,
//! their texts, the contract's tables and the evidence set's two lists of
//! normalisation steps.

// Each test file uses the part it needs.
#![allow(dead_code)]
// Reads the vector files, the contract and the evidence set from disk,
// which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::PathBuf;

use pneuma_match::{Form, Norm};
use pneuma_rules::{parse_toml, Param};
use serde_json::Value;

/// The six vector files.
pub const FILES: [&str; 6] = [
    "word-break.json",
    "words.json",
    "normalise.json",
    "witness.json",
    "citations.json",
    "text-view.json",
];

/// The repository's root.
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A vector file of the match contract.
pub fn read_json(name: &str) -> Value {
    let path = root().join("spikes/vectors/match").join(name);
    let value: Value =
        serde_json::from_slice(&std::fs::read(path).expect("vector file")).expect("vector JSON");
    assert_eq!(value["contract"], "match", "{name}");
    assert_eq!(value["version"], "1", "{name}");
    value
}

/// A vector file's cases.
pub fn cases(name: &str) -> Vec<Value> {
    read_json(name)["cases"].as_array().expect("cases").clone()
}

/// A case's name.
pub fn name(case: &Value) -> &str {
    case["name"].as_str().expect("name")
}

/// The one case of the six files with this name.
pub fn case_named(wanted: &str) -> Value {
    let mut found = FILES
        .into_iter()
        .flat_map(cases)
        .filter(|c| name(c) == wanted);
    let case = found.next().unwrap_or_else(|| panic!("no case {wanted}"));
    assert!(found.next().is_none(), "two cases {wanted}");
    case
}

/// A count or offset as the vectors write it: a decimal string without a
/// leading zero.
pub fn count(v: &Value) -> usize {
    let text = v.as_str().expect("a count is a string");
    assert!(
        text == "0" || (!text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit())),
        "{text} is not a decimal count"
    );
    text.parse()
        .unwrap_or_else(|_| panic!("{text} is not a usize"))
}

/// Text as the vectors carry it: a string, a `utf8_hex` carrier, or a built
/// text `{"repeat": [[unit, times], ...]}`.
pub fn text(v: &Value) -> String {
    if let Some(s) = v.as_str() {
        return s.to_string();
    }
    if let Some(repeat) = v.get("repeat") {
        return repeat
            .as_array()
            .expect("a repeat list")
            .iter()
            .map(|pair| text(&pair[0]).repeat(count(&pair[1])))
            .collect();
    }
    let hex = v["utf8_hex"].as_str().expect("a utf8_hex carrier");
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    String::from_utf8(bytes).unwrap()
}

/// A normalisation by its name in the vectors.
pub fn norm(v: &Value) -> Norm {
    let n = v.as_str().expect("a normalisation");
    Norm::ALL
        .into_iter()
        .find(|m| m.name() == n)
        .unwrap_or_else(|| panic!("no normalisation {n}"))
}

/// A text-view case's parts, as owned texts.
pub fn parts(v: &Value) -> Vec<(Form, String)> {
    v.as_array()
        .expect("parts")
        .iter()
        .map(|p| {
            let form = p["form"].as_str().expect("a form");
            (
                Form::from_name(form).unwrap_or_else(|| panic!("no form {form}")),
                text(&p["text"]),
            )
        })
        .collect()
}

/// Borrowed parts, as `text_view` takes them.
pub fn borrowed(parts: &[(Form, String)]) -> Vec<(Form, &str)> {
    parts.iter().map(|(f, t)| (*f, t.as_str())).collect()
}

/// The evidence set's list of steps for a normalisation, from
/// `rules/evidence.toml` through the rule engine's loader.
pub fn evidence_steps(n: Norm) -> BTreeSet<String> {
    let text =
        std::fs::read_to_string(root().join("rules/evidence.toml")).expect("the evidence set");
    let rs = parse_toml(&text).unwrap_or_else(|e| panic!("evidence: {e}"));
    match rs.params().get(n.param()) {
        Some(Param::EnumList { enum_name, values }) => {
            assert_eq!(enum_name, "norm", "{}", n.param());
            values.clone()
        }
        other => panic!("{}: {other:?}", n.param()),
    }
}

/// The match contract.
pub fn contract() -> String {
    std::fs::read_to_string(root().join("docs/contracts/match.md")).expect("the contract")
}

/// The cells of a Markdown table row, split on `|` unless a backslash
/// escapes it, as `tools/ref/cases.py` splits them.
pub fn cells(line: &str) -> Vec<String> {
    let mut text = line.trim_matches(|c| c == ' ' || c == '\t');
    text = text.strip_prefix('|').unwrap_or(text);
    if text.ends_with('|') && !text.ends_with("\\|") {
        text = &text[..text.len() - 1];
    }
    let mut out = Vec::new();
    let mut cell = String::new();
    let mut escaped = false;
    for c in text.chars() {
        if c == '|' && !escaped {
            out.push(cell.trim_matches(' ').to_string());
            cell.clear();
        } else {
            cell.push(c);
        }
        escaped = c == '\\';
    }
    out.push(cell.trim_matches(' ').to_string());
    out
}

/// The body rows of the first table whose header's first cell is `first`,
/// as the generator reads them (`tools/make_match_vectors.py`,
/// `table_rows`).
pub fn table(markdown: &str, first: &str) -> Vec<Vec<String>> {
    let is_row = |l: &str| l.trim_start_matches([' ', '\t']).starts_with('|');
    let lines: Vec<&str> = markdown.lines().collect();
    let start = lines
        .iter()
        .position(|l| is_row(l) && cells(l)[0] == first)
        .unwrap_or_else(|| panic!("no table headed {first}"));
    lines[start + 2..]
        .iter()
        .take_while(|l| is_row(l))
        .map(|l| cells(l))
        .collect()
}

/// The text inside a cell's one code span.
pub fn code(cell: &str) -> &str {
    cell.strip_prefix('`')
        .and_then(|c| c.strip_suffix('`'))
        .filter(|c| !c.contains('`'))
        .unwrap_or_else(|| panic!("{cell} is not one code span"))
}
