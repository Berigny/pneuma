//! T15 (spec section 5): the 194-bit code round-trips as a decimal string
//! through serde_json, an MCP message, an export file and Node's BigInt.
//! Never a JSON number, a fixed-width integer or a double.

// Writes scratch files and runs Node for the round trip, which the library
// never does.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::path::PathBuf;
use std::process::Command;

use pneuma_codes::{Code, CodeSet, Record, Tagged, TaggedError, PLACE};
use pneuma_coordinate::{factors_value, Error};
use pneuma_lattice::Place;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const CODE: &str = "13207292023030205732745883381584504824830361771672278794240";

/// The record of `max-kind-of-trio-26`: 16 citations in kind 26 of trio 26.
fn the_record() -> Record {
    Record {
        place: Place::parse("b26-s26").unwrap(),
        citations: 16,
        constraint: true,
        adaptation: true,
        also: vec![],
    }
}

fn round_trip() -> Value {
    common::read_json("round-trip.json")
}

// A synthetic MCP result and export file, in the shapes of `round-trip.json`.
// Both are placeholders: design section 7 fixes which tools return codes,
// not where, and the export format is not specified yet.

#[derive(Serialize, Deserialize)]
struct Hit {
    id: String,
    codes: CodeSet,
}

#[derive(Serialize, Deserialize)]
struct Hits {
    hits: Vec<Hit>,
}

#[derive(Serialize, Deserialize)]
struct Content {
    #[serde(rename = "type")]
    kind: String,
    text: String,
}

#[derive(Serialize, Deserialize)]
struct McpResult {
    content: Vec<Content>,
    #[serde(rename = "structuredContent")]
    structured: Hits,
}

#[derive(Serialize, Deserialize)]
struct Message {
    jsonrpc: String,
    id: u32,
    result: McpResult,
}

#[derive(Serialize, Deserialize)]
struct ExportRecord {
    id: String,
    codes: CodeSet,
}

#[derive(Serialize, Deserialize)]
struct Export {
    records: Vec<ExportRecord>,
}

fn place_codes() -> CodeSet {
    CodeSet::from_codes(&the_record().codes(common::dictionaries()).unwrap())
}

fn message() -> String {
    let hits = || Hits {
        hits: vec![Hit {
            id: "synthetic-record-0001".to_string(),
            codes: place_codes(),
        }],
    };
    let m = Message {
        jsonrpc: "2.0".to_string(),
        id: 7,
        result: McpResult {
            content: vec![Content {
                kind: "text".to_string(),
                text: serde_json::to_string(&hits()).unwrap(),
            }],
            structured: hits(),
        },
    };
    serde_json::to_string(&m).unwrap()
}

fn export_file() -> String {
    let e = Export {
        records: vec![ExportRecord {
            id: "synthetic-record-0001".to_string(),
            codes: place_codes(),
        }],
    };
    serde_json::to_string_pretty(&e).unwrap() + "\n"
}

fn scratch() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("pneuma-round-trip");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn t15_the_code_is_encoded_from_the_walk() {
    let rt = round_trip();
    let codes = the_record().codes(common::dictionaries()).unwrap();
    let lattice = &codes[0];
    assert_eq!(lattice.coordinate.as_str(), CODE);
    assert_eq!(rt["code"], CODE);
    assert_eq!(lattice.coordinate.bits(), 194);
    assert_eq!(lattice.coordinate.as_str().len(), 59);
    assert_eq!(
        serde_json::to_value(Tagged::of(lattice)).unwrap(),
        rt["tagged"]
    );
}

#[test]
fn t15_serde_json_keeps_the_code_a_string() {
    let rt = round_trip();
    let code = Code::parse(CODE).unwrap();
    // A code serialises as a JSON string, and reads back equal.
    let text = serde_json::to_string(&code).unwrap();
    assert_eq!(text, format!("\"{CODE}\""));
    assert_eq!(serde_json::from_str::<Code>(&text).unwrap(), code);
    assert!(serde_json::to_value(&code).unwrap().is_string());
    let tagged: Tagged = serde_json::from_value(rt["tagged"].clone()).unwrap();
    let again: Tagged = serde_json::from_str(&serde_json::to_string(&tagged).unwrap()).unwrap();
    assert_eq!(again.coordinate.as_str(), CODE);
    assert_eq!(again, tagged);

    // A JSON number is never read as a code, however small.
    assert!(serde_json::from_str::<Code>(CODE).is_err());
    let number = serde_json::from_str::<Code>("18340530").unwrap_err();
    assert!(
        number.to_string().contains(
            "expected a coordinate/0 code: a JSON string holding a canonical decimal integer"
        ),
        "{number}"
    );
    assert!(serde_json::from_str::<Code>("\"018340530\"").is_err());
    let number_form = rt["as_json_number"]["text"].as_str().unwrap();
    assert!(serde_json::from_str::<Tagged>(number_form).is_err());

    // What the bug would do: serde_json reads the number as a double, and
    // the digits are gone.
    let lossy: Value = serde_json::from_str(number_form).unwrap();
    let n = &lossy["coordinate"];
    assert!(n.is_f64() && n.as_u64().is_none());
    assert_eq!(n.to_string(), rt["as_double"]["shortest"]);
    // The double's exact value, mantissa · 2^exponent, worked out in
    // decimal: not the code.
    let bits = n.as_f64().unwrap().to_bits();
    let mantissa = (bits & ((1 << 52) - 1)) | (1 << 52);
    let exponent = ((bits >> 52) & 0x7ff) as i32 - 1075;
    assert!(exponent > 0);
    let mut exact = Code::parse(&mantissa.to_string()).unwrap();
    for _ in 0..exponent {
        exact = exact.times(2).unwrap();
    }
    assert_eq!(
        exact.as_str(),
        rt["as_double"]["exact_value_of_that_double"]
    );
    assert_ne!(exact.as_str(), CODE);

    // evidence/0's parser refuses the number outright, and coordinate/0's
    // decode of a number is P_COORDINATE_SYNTAX.
    let err = pneuma_evidence::json::parse(number_form.as_bytes()).unwrap_err();
    assert_eq!(err.code.as_str(), rt["as_json_number"]["evidence0_parse"]);
    let as_number = pneuma_evidence::json::Value::Number(n.as_f64().unwrap());
    let lattice = common::dictionaries().lattice();
    assert_eq!(lattice.decode_value(&as_number), Err(Error::Syntax));
    assert_eq!(
        rt["as_json_number"]["decode_of_the_number"],
        json!({"code": "P_COORDINATE_SYNTAX"})
    );
}

#[test]
fn t15_the_mcp_message_carries_the_code_twice_as_strings() {
    let rt = round_trip();
    // Built from the record's codes, the message is the vector, byte for
    // byte.
    let ours = message();
    assert_eq!(ours, rt["mcp_message"].as_str().unwrap());
    // Read back, at both paths: in structuredContent, and inside the JSON
    // text of the content item.
    let m: Message = serde_json::from_str(&ours).unwrap();
    let structured = m.result.structured.hits[0].codes.place().unwrap()[0]
        .coordinate
        .clone();
    let inner: Hits = serde_json::from_str(&m.result.content[0].text).unwrap();
    let in_text = inner.hits[0].codes.place().unwrap()[0].coordinate.clone();
    assert_eq!(structured.as_str(), CODE);
    assert_eq!(in_text.as_str(), CODE);
    // The same paths as untyped JSON: strings, not numbers.
    let v: Value = serde_json::from_str(&ours).unwrap();
    assert_eq!(
        v["result"]["structuredContent"]["hits"][0]["codes"][PLACE][0]["coordinate"],
        CODE
    );
    let text: Value =
        serde_json::from_str(v["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(text["hits"][0]["codes"][PLACE][0]["coordinate"], CODE);
}

#[test]
fn t15_the_export_file_round_trips_through_disk() {
    let rt = round_trip();
    let d = common::dictionaries();
    let ours = export_file();
    assert_eq!(ours, rt["export_file"].as_str().unwrap());
    let path = scratch().join("export-only.json");
    std::fs::write(&path, &ours).unwrap();
    let back = std::fs::read_to_string(&path).unwrap();
    assert_eq!(back, ours);
    let e: Export = serde_json::from_str(&back).unwrap();
    let place = e.records[0].codes.place().unwrap();
    assert_eq!(place[0].coordinate.as_str(), CODE);
    // Read under the dictionary the tagged form names, and no other.
    let facets = place[0].read(d).unwrap();
    assert_eq!(
        serde_json::to_value(to_json(&factors_value(&facets))).unwrap(),
        rt["facets"]
    );
    assert_eq!(place[1].profile, "pneuma-kinds-b26/0");
    assert!(place[1].read(d).is_ok());

    // A tagged form whose profile is not its dictionary's, or whose
    // dictionary this reader lacks, or whose code does not decode there.
    let mut wrong = place[0].clone();
    wrong.profile = "pneuma-kinds-b26/0".to_string();
    assert_eq!(wrong.read(d), Err(TaggedError::ProfileMismatch));
    assert_eq!(TaggedError::ProfileMismatch.to_string(), "profile-mismatch");
    let mut unknown = place[0].clone();
    unknown.dictionary =
        "sha256:28ec5d10ee5e6e5fd8effc7515e9adec7f049f75beeccce5064d738d922cac71".to_string();
    assert_eq!(unknown.read(d), Err(TaggedError::UnknownDictionary));
    assert_eq!(
        TaggedError::UnknownDictionary.to_string(),
        "unknown-dictionary"
    );
    let mut foreign = place[1].clone();
    foreign.coordinate = Code::parse(CODE).unwrap();
    assert_eq!(
        foreign.read(d),
        Err(TaggedError::Decode(Error::UnknownFactor))
    );
    // A decode error displays as the decode error does, detail included.
    let facet = Error::UnknownFacet {
        facet: "b0".to_string(),
    };
    assert_eq!(
        TaggedError::Decode(facet.clone()).to_string(),
        "P_COORDINATE_UNKNOWN_FACET (\"b0\")"
    );
    assert_eq!(facet.to_string(), "P_COORDINATE_UNKNOWN_FACET (\"b0\")");
    // More or fewer than three members is not a tagged form.
    let extra = json!({"profile": "pneuma-lattice/0", "dictionary": place[0].dictionary, "coordinate": "5", "name": "x"});
    assert!(serde_json::from_value::<Tagged>(extra).is_err());
    assert!(serde_json::from_value::<Tagged>(
        json!({"profile": "pneuma-lattice/0", "coordinate": "5"})
    )
    .is_err());
    // A repeated code name is refused.
    assert!(serde_json::from_str::<CodeSet>(r#"{"place": [], "place": []}"#).is_err());
    // A set of codes is an object, never a list.
    let list = serde_json::from_str::<CodeSet>("[]").unwrap_err();
    assert!(
        list.to_string()
            .contains("expected an object of code names, each a list of tagged forms"),
        "{list}"
    );
}

fn to_json(v: &pneuma_evidence::json::Value) -> Value {
    serde_json::from_str(&pneuma_evidence::canon::canonicalize(v)).unwrap()
}

/// Rust writes the MCP message and the export file; Node 22 reads them with
/// `tests/js/roundtrip.mjs`, checks the code with BigInt, and writes its own
/// copies back; Rust reads those. Needs `node` on the path (or `NODE`);
/// `PNEUMA_SKIP_NODE=1` skips this test where Node is not installed, and CI
/// never sets it.
#[test]
fn t15_node_reads_what_rust_wrote_and_writes_it_back() {
    let node = std::env::var("NODE").unwrap_or_else(|_| "node".to_string());
    if Command::new(&node).arg("--version").output().is_err() {
        assert!(
            std::env::var_os("PNEUMA_SKIP_NODE").is_some(),
            "node not found: install Node 22, set NODE, or set PNEUMA_SKIP_NODE=1 to skip"
        );
        return;
    }
    let dir = scratch().join("node");
    std::fs::create_dir_all(&dir).unwrap();
    for f in ["node-mcp.json", "node-export.json", "node-bigint.json"] {
        let _ = std::fs::remove_file(dir.join(f));
    }
    std::fs::write(dir.join("mcp.json"), message()).unwrap();
    std::fs::write(dir.join("export.json"), export_file()).unwrap();
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/js/roundtrip.mjs");
    let out = Command::new(&node)
        .arg(&script)
        .arg("--rust")
        .arg(&dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "node failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("Rust's files included"));

    let rt = round_trip();
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap();
    assert_eq!(read("node-mcp.json"), rt["mcp_message"].as_str().unwrap());
    assert_eq!(
        read("node-export.json"),
        rt["export_file"].as_str().unwrap()
    );
    let e: Export = serde_json::from_str(&read("node-export.json")).unwrap();
    let place = e.records[0].codes.place().unwrap();
    assert_eq!(place[0].coordinate.as_str(), CODE);
    assert!(place[0].read(common::dictionaries()).is_ok());
    #[derive(Deserialize)]
    struct Big {
        code: Code,
        times462: Code,
    }
    let big: Big = serde_json::from_str(&read("node-bigint.json")).unwrap();
    assert_eq!(big.code.as_str(), CODE);
    // BigInt's product and Rust's exact decimal product agree.
    assert_eq!(big.times462, big.code.times(462).unwrap());
}
