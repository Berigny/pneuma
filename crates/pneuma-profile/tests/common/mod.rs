//! Shared by the crate's tests: the vector files of
//! `spikes/vectors/profile/`, and their records as typed values.

// Each test file uses the part it needs.
#![allow(dead_code)]
// Reads the vector files from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use pneuma_evidence::json::{self, Value as Cer};
use pneuma_profile::{Actor, Content, Data, Kind, Record, RecordId, Subject, SubjectType};
use serde_json::Value;

/// The repository's root.
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A vector file of the profile contract.
pub fn read_json(name: &str) -> Value {
    let path = root().join("spikes/vectors/profile").join(name);
    let value: Value =
        serde_json::from_slice(&std::fs::read(path).expect("vector file")).expect("vector JSON");
    assert_eq!(value["contract"], "profile", "{name}");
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

/// A JSON value as the evidence store parses it, through its text.
pub fn cer(v: &Value) -> Cer {
    json::parse(serde_json::to_string(v).unwrap().as_bytes()).unwrap()
}

/// Profile data from a vector's JSON: strings, lists and objects.
pub fn data(v: &Value) -> Data {
    match v {
        Value::String(s) => Data::text(s.as_str()),
        Value::Array(items) => Data::List(items.iter().map(data).collect()),
        Value::Object(fields) => Data::map(fields.iter().map(|(k, v)| (k.as_str(), data(v)))),
        other => panic!("not profile data: {other}"),
    }
}

/// The typed record a vector's `input.record` describes.
pub fn record(r: &Value) -> Record {
    let kind = Kind::from_name(r["kind"].as_str().unwrap()).unwrap();
    let actor = &r["actor"];
    let id = actor["id"].as_str().unwrap().to_string();
    let actor = match actor["kind"].as_str().unwrap() {
        "service" => {
            assert_eq!(id, pneuma_profile::SERVICE);
            Actor::Service
        }
        "human" => Actor::Human { id },
        "agent" => Actor::Agent {
            id,
            on_behalf_of: actor["on_behalf_of"].as_str().unwrap().to_string(),
        },
        other => panic!("actor kind {other}"),
    };
    let content = &r["content"];
    let content = if let Some(hash) = content.get("hash") {
        Content::Blob {
            hash: hash.as_str().unwrap().to_string(),
        }
    } else if kind == Kind::Rules {
        Content::RuleSet(cer(&content["inline"]))
    } else {
        Content::Inline(data(&content["inline"]))
    };
    Record {
        kind,
        subject: Subject {
            kind: SubjectType::from_name(r["subject"]["type"].as_str().unwrap()).unwrap(),
            key: r["subject"]["key"].as_str().unwrap().to_string(),
        },
        actor,
        at: r["at"].as_str().unwrap().to_string(),
        prev: r["prev"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| RecordId::parse(id.as_str().unwrap()).unwrap())
            .collect(),
        content,
        data: data(&r["data"]),
    }
}

/// The records of `objects.json`, by case name, O10 left out.
pub fn records() -> Vec<(String, Record, Value)> {
    cases("objects.json")
        .iter()
        .filter(|c| c["input"].get("record").is_some())
        .map(|c| {
            (
                name(c).to_string(),
                record(&c["input"]["record"]),
                c["expect"].clone(),
            )
        })
        .collect()
}

/// The record of one O case.
pub fn record_named(wanted: &str) -> Record {
    records()
        .into_iter()
        .find(|(n, _, _)| n == wanted)
        .unwrap_or_else(|| panic!("no case {wanted}"))
        .1
}

/// Bytes from lowercase hex.
pub fn unhex(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0, "{hex}");
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

/// Lowercase hex of bytes.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The bytes a `utf8_hex` carrier holds.
pub fn carried(v: &Value) -> Vec<u8> {
    unhex(v["utf8_hex"].as_str().expect("a utf8_hex carrier"))
}

/// A scratch folder of a test's own under Cargo's test temp folder,
/// removed when dropped.
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new(label: &str) -> Scratch {
        static N: AtomicUsize = AtomicUsize::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pneuma-profile-{label}-{}-{n}", std::process::id()));
        if dir.exists() {
            std::fs::remove_dir_all(&dir).unwrap();
        }
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
