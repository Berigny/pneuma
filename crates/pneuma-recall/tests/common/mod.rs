//! Shared by the crate's tests: the vector files of `spikes/vectors/recall/`,
//! log items built from them, and the state contract's scripted sessions.

#![allow(dead_code)]
// Reads the vector files, which the library never does.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]
// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use pneuma_grade::Grade;
use pneuma_match::Form;
use pneuma_profile::{
    Actor, Content, Data, Kind, LogItem, Period, Record, RecordId, Seq, Subject, SubjectType,
};
use pneuma_recall::{Candidate, MemTexts};
use pneuma_vault::Key;
use serde_json::Value;

/// The repository's root.
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A vector file of a contract, checked against the envelope's top.
pub fn read_json(contract: &str, file: &str) -> Value {
    let path = root().join("spikes/vectors").join(contract).join(file);
    let value: Value =
        serde_json::from_slice(&std::fs::read(path).expect("vector file")).expect("vector JSON");
    assert_eq!(value["contract"], contract, "{file}");
    assert_eq!(value["version"], "1", "{file}");
    value
}

/// Every case of one of this contract's files.
pub fn cases(file: &str) -> Vec<Value> {
    read_json("recall", file)["cases"]
        .as_array()
        .expect("cases")
        .clone()
}

/// A case's name.
pub fn name(case: &Value) -> &str {
    case["name"].as_str().expect("name")
}

/// A decimal string.
pub fn dec(v: &Value) -> u64 {
    let text = v.as_str().expect("a decimal is a string");
    assert!(
        text == "0" || (!text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit())),
        "{text} is not a decimal"
    );
    text.parse().unwrap()
}

/// A text member, or a `utf8_hex` carrier.
pub fn text(v: &Value) -> String {
    if let Some(s) = v.as_str() {
        return s.to_string();
    }
    let hex = v["utf8_hex"].as_str().expect("text or utf8_hex");
    String::from_utf8(hex_bytes(hex)).unwrap()
}

/// Bytes from hex.
pub fn hex_bytes(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

/// A key from hex.
pub fn key(hex: &str) -> Key {
    Key::new(&hex_bytes(hex)).unwrap()
}

/// A record id.
pub fn id(v: &Value) -> RecordId {
    RecordId::parse(v.as_str().expect("an id is a string")).expect("an id")
}

/// A list of strings.
pub fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .expect("a list")
        .iter()
        .map(|s| s.as_str().unwrap().to_string())
        .collect()
}

/// Parts as the vectors write them: a form and a text each.
pub fn parts(v: &Value) -> Vec<(Form, String)> {
    v.as_array()
        .map(|list| {
            list.iter()
                .map(|p| {
                    let form = match p[0].as_str().unwrap() {
                        "text" => Form::Text,
                        "json" => Form::Json,
                        other => panic!("no form {other}"),
                    };
                    (form, text(&p[1]))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The service's `at` for items the index reads no time of.
const AT: &str = "2026-12-14T10:00:00.000Z";

/// A log item from an index case's item, and its parts into `texts`. The
/// record is shaped as far as the index reads it: kind, data, content and,
/// for an erasure, the subject; its id is the vector's, not its seal.
pub fn item(v: &Value, texts: &mut MemTexts) -> LogItem {
    let kind = Kind::from_name(v["kind"].as_str().unwrap()).unwrap();
    let rid = id(&v["id"]);
    let data = Data::map(
        v["data"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, x)| (k.as_str(), Data::text(x.as_str().unwrap()))),
    );
    let content = if v["blob"].as_bool().unwrap() {
        Content::Blob {
            hash: format!("sha256:{}", "0".repeat(64)),
        }
    } else {
        Content::Inline(Data::map(Vec::<(String, Data)>::new()))
    };
    let subject = match v.get("erases") {
        Some(e) => Subject {
            kind: SubjectType::Record,
            key: e.as_str().unwrap().to_string(),
        },
        None => Subject {
            kind: SubjectType::SelfKey,
            key: "0".repeat(32),
        },
    };
    if let Some(p) = v.get("parts") {
        texts.insert(rid.clone(), parts(p));
    }
    LogItem {
        seq: Seq(dec(&v["seq"])),
        received_at: pneuma_evidence::time::parse("2026-12-14T10:00:00Z").unwrap(),
        id: rid,
        record: Record {
            kind,
            subject,
            actor: Actor::Service,
            at: AT.to_string(),
            prev: Vec::new(),
            content,
            data,
        },
    }
}

/// A candidate from a query case's.
pub fn candidate(v: &Value) -> Candidate {
    Candidate {
        record: id(&v["record"]),
        seq: Seq(dec(&v["seq"])),
        kind: Kind::from_name(v["kind"].as_str().unwrap()).unwrap(),
        path: v.get("path").map(|p| p.as_str().unwrap().to_string()),
        matched: v.get("matched").map(|m| m.as_bool().unwrap()),
        written: Period(i64::try_from(dec(&v["written"])).unwrap()),
        grade: Grade::from_name(v["grade"].as_str().unwrap()).unwrap(),
        score: u16::try_from(dec(&v["score"])).unwrap(),
        ticks: dec(&v["ticks"]),
        erased: v["erased"].as_bool().unwrap(),
        withdrawn: v["withdrawn"].as_bool().unwrap(),
        place: v.get("place").map(|p| p.as_str().unwrap().to_string()),
        also: strings(&v["also"]),
        citations: dec(&v["citations"]),
        terms: usize::try_from(dec(&v["terms"])).unwrap(),
    }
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

/// The typed record a state vector's log item carries.
pub fn record(r: &Value) -> Record {
    let kind = Kind::from_name(r["kind"].as_str().unwrap()).unwrap();
    let actor = &r["actor"];
    let who = actor["id"].as_str().unwrap().to_string();
    let actor = match actor["kind"].as_str().unwrap() {
        "service" => Actor::Service,
        "human" => Actor::Human { id: who },
        "agent" => Actor::Agent {
            id: who,
            on_behalf_of: actor["on_behalf_of"].as_str().unwrap().to_string(),
        },
        other => panic!("actor kind {other}"),
    };
    let content = &r["content"];
    let content = match content.get("hash") {
        Some(hash) => Content::Blob {
            hash: hash.as_str().unwrap().to_string(),
        },
        None => Content::Inline(data(&content["inline"])),
    };
    Record {
        kind,
        subject: Subject {
            kind: SubjectType::from_name(r["subject"]["type"].as_str().unwrap()).unwrap(),
            key: r["subject"]["key"].as_str().unwrap().to_string(),
        },
        actor,
        at: r["at"].as_str().unwrap().to_string(),
        prev: r["prev"].as_array().unwrap().iter().map(id).collect(),
        content,
        data: data(&r["data"]),
    }
}

/// The log of one of the state contract's scripted sessions, as a fact log.
pub fn session_log(wanted: &str) -> pneuma_profile::MemFactLog {
    let case = read_json("state", "sessions.json")["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| name(c) == wanted)
        .unwrap_or_else(|| panic!("no case {wanted}"))
        .clone();
    let mut log = pneuma_profile::MemFactLog::new();
    for v in case["input"]["log"].as_array().unwrap() {
        log.push(LogItem {
            seq: Seq(dec(&v["seq"])),
            received_at: pneuma_evidence::time::parse(v["received_at"].as_str().unwrap()).unwrap(),
            id: id(&v["id"]),
            record: record(&v["record"]),
        })
        .unwrap();
    }
    log
}
