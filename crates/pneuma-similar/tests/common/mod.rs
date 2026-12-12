//! Shared by the crate's tests: the vector files of `spikes/vectors/similar/`
//! and throwaway similarity folders.

#![allow(dead_code)]
// Reads the vector files and writes throwaway folders, which the library's
// pure part never does.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]
// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use pneuma_similar::{Entry, ModelError, ModelVersion, SimilarityModel, TestModel};
use serde_json::Value;

/// The repository's root.
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A vector file of this contract, checked against the envelope's top.
pub fn read_json(file: &str) -> Value {
    let path = root().join("spikes/vectors/similar").join(file);
    let value: Value =
        serde_json::from_slice(&std::fs::read(path).expect("vector file")).expect("vector JSON");
    assert_eq!(value["contract"], "similar", "{file}");
    assert_eq!(value["version"], "1", "{file}");
    value
}

/// Every case of a file.
pub fn cases(file: &str) -> Vec<Value> {
    read_json(file)["cases"].as_array().expect("cases").clone()
}

/// A case's name.
pub fn name(case: &Value) -> &str {
    case["name"].as_str().expect("name")
}

/// A decimal string as the vectors write counts and limits.
pub fn dec(v: &Value) -> u32 {
    let text = v.as_str().expect("a count is a string");
    assert!(
        text == "0" || (!text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit())),
        "{text} is not a decimal"
    );
    text.parse().unwrap()
}

/// A small number the vectors write as JSON: hundredths, buckets, floors
/// and limits.
pub fn small(v: &Value) -> u8 {
    u8::try_from(v.as_u64().expect("a small number")).unwrap()
}

/// Text as the vectors carry it: printable ASCII, or a `utf8_hex` carrier.
pub fn text(v: &Value) -> String {
    if let Some(s) = v.as_str() {
        return s.to_owned();
    }
    let hex = v["utf8_hex"].as_str().expect("utf8_hex");
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    String::from_utf8(bytes).unwrap()
}

/// Bytes from a `utf8_hex` carrier.
pub fn hex_bytes(v: &Value) -> Vec<u8> {
    text(v).into_bytes()
}

/// A list of decimal counts.
pub fn counts(v: &Value) -> Vec<u32> {
    v.as_array().expect("counts").iter().map(dec).collect()
}

/// An entry of a list of decimal counts.
pub fn entry(v: &Value) -> Entry {
    Entry::new(counts(v)).expect("an entry within MAX_WORDS")
}

/// The test model with a case's limit, or the default.
pub fn model(v: &Value) -> TestModel {
    if v.is_null() {
        TestModel::new()
    } else {
        TestModel::with_max_words(dec(v)).expect("a limit within MAX_WORDS")
    }
}

/// The error a code names.
pub fn model_error(code: &str) -> ModelError {
    *ModelError::ALL
        .iter()
        .find(|e| e.code() == code)
        .unwrap_or_else(|| panic!("no model error {code}"))
}

/// A model that cannot run here: its runtime is missing.
pub struct Unavailable;

impl SimilarityModel for Unavailable {
    fn version(&self) -> ModelVersion {
        TestModel::new().version()
    }

    fn vector(&self, _text: &str) -> Result<Entry, ModelError> {
        Err(ModelError::Unavailable)
    }
}

static NEXT: AtomicU32 = AtomicU32::new(0);

/// A new empty folder under the system's temporary folder, removed when
/// dropped.
pub struct Scratch(PathBuf);

impl Scratch {
    pub fn new(tag: &str) -> Scratch {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let path =
            std::env::temp_dir().join(format!("pneuma-similar-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Scratch(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Every file under `dir`, at any depth, in name order.
pub fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// Items for a build: (record id, text) pairs.
pub fn items(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(id, t)| ((*id).to_owned(), (*t).to_owned()))
        .collect()
}
