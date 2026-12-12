//! Shared by the crate's tests: the vector file of `spikes/vectors/screen/`.

#![allow(dead_code)]
// Reads the vector file from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use std::collections::BTreeMap;

use pneuma_screen::Class;
use serde_json::Value;

/// The one vector file for this contract.
pub const FILE: &str = "cases.json";

/// The repository's root.
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The screen vector file.
pub fn read_json() -> Value {
    let path = root().join("spikes/vectors/screen").join(FILE);
    let value: Value =
        serde_json::from_slice(&std::fs::read(path).expect("vector file")).expect("vector JSON");
    assert_eq!(value["contract"], "screen", "{FILE}");
    assert_eq!(value["version"], "1", "{FILE}");
    value
}

/// Every case.
pub fn cases() -> Vec<Value> {
    read_json()["cases"].as_array().expect("cases").clone()
}

/// A case's name.
pub fn name(case: &Value) -> &str {
    case["name"].as_str().expect("name")
}

/// The one case with this name.
pub fn case_named(wanted: &str) -> Value {
    let mut found = cases().into_iter().filter(|c| name(c) == wanted);
    let case = found.next().unwrap_or_else(|| panic!("no case {wanted}"));
    assert!(found.next().is_none(), "two cases {wanted}");
    case
}

/// A count or offset as the vectors write it: a decimal string.
pub fn count(v: &Value) -> usize {
    let text = v.as_str().expect("a count is a string");
    assert!(
        text == "0" || (!text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit())),
        "{text} is not a decimal count"
    );
    text.parse()
        .unwrap_or_else(|_| panic!("{text} is not a usize"))
}

/// A counts object as the vectors write it: class names to decimal strings,
/// with every class present and missing classes at zero.
pub fn counts(v: &Value) -> BTreeMap<Class, u32> {
    let mut m: BTreeMap<Class, u32> = Class::ALL.iter().copied().map(|c| (c, 0)).collect();
    for (name, c) in v.as_object().expect("counts object").iter() {
        let class = Class::ALL
            .iter()
            .copied()
            .find(|c| c.name() == name)
            .unwrap_or_else(|| panic!("no class {name}"));
        m.insert(class, count(c) as u32);
    }
    m
}

/// Bytes as the vectors carry them: a string, a `utf8_hex` carrier, or a built
/// text `{"repeat": [[unit, times], ...]}`.
pub fn bytes(v: &Value) -> Vec<u8> {
    if let Some(s) = v.as_str() {
        return s.as_bytes().to_vec();
    }
    if let Some(repeat) = v.get("repeat") {
        return repeat
            .as_array()
            .expect("a repeat list")
            .iter()
            .flat_map(|pair| {
                let unit = bytes(&pair[0]);
                let times = count(&pair[1]);
                unit.iter()
                    .cycle()
                    .take(unit.len() * times)
                    .copied()
                    .collect::<Vec<u8>>()
            })
            .collect();
    }
    let hex = v["utf8_hex"].as_str().expect("a utf8_hex carrier");
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}
