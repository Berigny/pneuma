//! Shared by the codes tests: the vector files and the dictionaries.

#![allow(dead_code)]
// Reads the vector files from disk, which the library never does.
#![allow(clippy::disallowed_methods)]

use std::path::PathBuf;
use std::sync::OnceLock;

use pneuma_codes::Record;
use pneuma_lattice::{Dictionaries, Place};
use serde_json::Value;

pub fn vectors() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spikes/vectors")
}

pub fn read_bytes(name: &str) -> Vec<u8> {
    std::fs::read(vectors().join(name)).expect("vector file")
}

pub fn read_json(name: &str) -> Value {
    serde_json::from_slice(&read_bytes(name)).expect("vector JSON")
}

/// All 703 dictionaries, loaded once per test binary.
pub fn dictionaries() -> &'static Dictionaries {
    static D: OnceLock<Dictionaries> = OnceLock::new();
    D.get_or_init(|| Dictionaries::load().expect("the dictionaries load"))
}

/// A record of `records.json` as the codes crate takes it.
pub fn record_of(v: &Value) -> Record {
    let place = |a: &Value| Place::parse(a.as_str().expect("address")).expect("a place");
    Record {
        place: place(&v["place"]),
        citations: v["citations"].as_u64().expect("citations") as u32,
        constraint: v["constraint"].as_bool().expect("constraint"),
        adaptation: v["adaptation"].as_bool().expect("adaptation"),
        also: v["also"]
            .as_array()
            .expect("also")
            .iter()
            .map(place)
            .collect(),
    }
}
