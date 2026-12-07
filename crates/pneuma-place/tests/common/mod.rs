//! Shared by the crate's tests: the vector files of `spikes/vectors/place/`,
//! their values as typed ones, the contract's tables and the place set's
//! type list.

// Each test file uses the part it needs.
#![allow(dead_code)]
// Reads the vector files, the contract and the place set from disk, which
// the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use pneuma_place::{
    BadEntry, Band, Cover, DefaultPlace, Mode, Open, Part, PartKind, Place, TypeList,
};
use pneuma_rules::{parse_toml, Param};
use serde_json::{json, Value};

/// The repository's root.
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A vector file of the place contract.
pub fn read_json(name: &str) -> Value {
    let path = root().join("spikes/vectors/place").join(name);
    let value: Value =
        serde_json::from_slice(&std::fs::read(path).expect("vector file")).expect("vector JSON");
    assert_eq!(value["contract"], "place", "{name}");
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

/// The one case of the four files with this name.
pub fn case_named(wanted: &str) -> Value {
    let mut found = [
        "defaults.json",
        "evidences.json",
        "counts.json",
        "bands.json",
    ]
    .into_iter()
    .flat_map(cases)
    .filter(|c| name(c) == wanted);
    let case = found.next().unwrap_or_else(|| panic!("no case {wanted}"));
    assert!(found.next().is_none(), "two cases {wanted}");
    case
}

/// Text as the vectors carry it: a string, or a `utf8_hex` carrier.
pub fn text(v: &Value) -> String {
    if let Some(s) = v.as_str() {
        return s.to_string();
    }
    let hex = v["utf8_hex"].as_str().expect("a utf8_hex carrier");
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    String::from_utf8(bytes).unwrap()
}

/// A case's parts.
pub fn parts(v: &Value) -> Vec<Part> {
    v.as_array()
        .expect("parts")
        .iter()
        .map(|p| {
            let kind = p["kind"].as_str().expect("a kind");
            Part {
                kind: PartKind::from_name(kind).unwrap_or_else(|| panic!("no kind {kind}")),
                media_type: p.get("media_type").map(text),
            }
        })
        .collect()
}

/// A case's open set.
pub fn open(v: &Value) -> Open {
    let addresses: Vec<&str> = v
        .as_array()
        .expect("an open set")
        .iter()
        .map(|a| a.as_str().expect("an address"))
        .collect();
    Open::parse(addresses).expect("addresses")
}

/// A case's type list, keyed by mode.
pub fn lists(v: &Value) -> BTreeMap<Mode, Vec<String>> {
    v.as_object()
        .expect("a type list")
        .iter()
        .map(|(key, entries)| {
            let mode = TypeList::list_mode(key).unwrap_or_else(|| panic!("no list {key}"));
            let entries = entries
                .as_array()
                .expect("entries")
                .iter()
                .map(|e| e.as_str().expect("an entry").to_string())
                .collect();
            (mode, entries)
        })
        .collect()
}

/// A case's type list, read.
pub fn types(v: &Value) -> Result<TypeList, Vec<BadEntry>> {
    TypeList::new(&lists(v))
}

/// The refusal as the vectors write it.
pub fn refused_json(bad: &[BadEntry]) -> Value {
    Value::from(
        bad.iter()
            .map(|b| {
                json!({"problem": b.error.code(), "list": TypeList::list_name(b.mode), "entry": b.entry})
            })
            .collect::<Vec<_>>(),
    )
}

/// A place by address.
pub fn place(v: &Value) -> Place {
    let text = v.as_str().expect("an address");
    Place::parse(text).unwrap_or_else(|| panic!("{text} is not a place"))
}

/// `{place, also}` as a typed place.
pub fn placed(v: &Value) -> DefaultPlace {
    DefaultPlace {
        place: place(&v["place"]),
        also: v["also"]
            .as_array()
            .expect("also")
            .iter()
            .map(place)
            .collect(),
    }
}

/// A place as the vectors write it.
pub fn placed_json(p: &DefaultPlace) -> Value {
    json!({
        "place": p.place.to_string(),
        "also": p.also.iter().map(ToString::to_string).collect::<Vec<_>>(),
    })
}

/// A count as the vectors write it: a decimal string without a leading
/// zero, within u64.
pub fn count(v: &Value) -> u64 {
    let text = v.as_str().expect("a count is a string");
    assert!(
        text == "0" || (!text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit())),
        "{text} is not a decimal count"
    );
    text.parse()
        .unwrap_or_else(|_| panic!("{text} is not a u64"))
}

/// `{size, shared_with_c}` as a cover.
pub fn cover(v: &Value) -> Cover {
    Cover {
        size: count(&v["size"]),
        shared_with_c: count(&v["shared_with_c"]),
    }
}

/// A bands case's input: the candidate's count, the parent's cover and the
/// siblings'.
pub fn band_input(input: &Value) -> (u64, Cover, Vec<Cover>) {
    let siblings = input["siblings"]
        .as_array()
        .expect("siblings")
        .iter()
        .map(cover)
        .collect();
    (count(&input["c"]), cover(&input["parent"]), siblings)
}

/// Bands as the vectors write them.
pub fn bands_json(bands: &[Band]) -> Value {
    let list: Vec<Value> = bands
        .iter()
        .map(|b| match b.sibling() {
            Some(i) => json!({"band": b.name(), "sibling": i}),
            None => json!({"band": b.name()}),
        })
        .collect();
    json!({ "bands": list })
}

/// The type list of `rules/place.toml`: each mode's list, as a set, since
/// the place set keeps an enum list's values without order.
pub fn place_sets_lists() -> BTreeMap<Mode, BTreeSet<String>> {
    let text = std::fs::read_to_string(root().join("rules/place.toml")).expect("the place set");
    let rs = parse_toml(&text).unwrap_or_else(|e| panic!("place: {e}"));
    rs.params()
        .iter()
        .filter(|(name, _)| name.ends_with("_parts"))
        .map(|(name, param)| {
            let mode = TypeList::list_mode(name).unwrap_or_else(|| panic!("no mode's list {name}"));
            match param {
                Param::EnumList { enum_name, values } => {
                    assert_eq!(enum_name, "part", "{name}");
                    (mode, values.clone())
                }
                other => panic!("{name}: {other:?}"),
            }
        })
        .collect()
}

/// The place contract.
pub fn contract() -> String {
    std::fs::read_to_string(root().join("docs/contracts/place.md")).expect("the contract")
}

/// The cells of a Markdown table row, split on `|` unless a backslash
/// escapes it, as `tools/ref/cases.py` splits them.
pub fn cells(line: &str) -> Vec<String> {
    let mut text = line.trim();
    text = text.strip_prefix('|').unwrap_or(text);
    if text.ends_with('|') && !text.ends_with("\\|") {
        text = &text[..text.len() - 1];
    }
    let mut out = Vec::new();
    let mut cell = String::new();
    let mut escaped = false;
    for c in text.chars() {
        if c == '|' && !escaped {
            out.push(cell.trim().to_string());
            cell.clear();
        } else {
            cell.push(c);
        }
        escaped = c == '\\';
    }
    out.push(cell.trim().to_string());
    out
}

/// The body rows of the first table whose header's first cell is `first`,
/// as the generator reads them (`tools/make_place_vectors.py`,
/// `table_rows`).
pub fn table(markdown: &str, first: &str) -> Vec<Vec<String>> {
    let lines: Vec<&str> = markdown.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.trim_start().starts_with('|') && cells(l)[0] == first)
        .unwrap_or_else(|| panic!("no table headed {first}"));
    lines[start + 2..]
        .iter()
        .take_while(|l| l.trim_start().starts_with('|'))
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
