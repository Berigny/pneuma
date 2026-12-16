//! The app's own tests of the crate's surface (Epic 43, E43-T01): what
//! CER's command line and bindings tested in CER, and the crate's own tests
//! did not, so that cargo-mutants finds no mutant here that a test misses.
//! Each test reads the crate's vectors under `evidence/test-vectors/` where
//! they hold the answer, and otherwise names it.

use std::fs;
use std::path::{Path, PathBuf};

use pneuma_evidence::api;
use pneuma_evidence::canon;
use pneuma_evidence::error::{Code, Error};
use pneuma_evidence::json::{self, Value, MAX_DEPTH};
use pneuma_evidence::object;
use pneuma_evidence::time::{self, TimestampError};
use pneuma_evidence::verify::{self, Store};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evidence/test-vectors")
}

fn load(path: &Path) -> Value {
    json::parse(&fs::read(path).expect("a vector file")).expect("JSON")
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).expect(key)
}

/// The object cases whose `expect.ok` holds, with their files' bytes and
/// expected ids.
fn valid_objects() -> Vec<(String, Vec<u8>, String)> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(root().join("objects"))
        .expect("objects")
        .map(|e| e.expect("entry").path())
        .collect();
    dirs.sort();
    let mut out = Vec::new();
    for dir in dirs {
        let case = load(&dir.join("case.json"));
        let expect = case.get("expect").expect("expect");
        if expect.get("ok") != Some(&Value::Bool(true)) {
            continue;
        }
        let bytes = fs::read(dir.join("object.json")).expect("object.json");
        let id = text(expect, "id").to_owned();
        out.push((dir.display().to_string(), bytes, id));
    }
    assert_eq!(out.len(), 5, "valid object cases");
    out
}

#[test]
fn canonicalize_and_content_hash_give_the_canon_vectors() {
    let cases = load(&root().join("canon.json"));
    let mut checked = 0;
    for c in cases.as_array().expect("cases") {
        let Some(want) = c.get("expected").and_then(Value::as_str) else {
            continue;
        };
        let input = text(c, "input").as_bytes();
        assert_eq!(api::canonicalize(input).expect("parses"), want);
        assert_eq!(
            api::content_hash(input).expect("parses"),
            canon::sha256_hex(want.as_bytes())
        );
        checked += 1;
    }
    assert_eq!(checked, 7);
    // Bytes that are not JSON fail with the parse code at both entry points.
    for f in [api::canonicalize, api::content_hash] {
        assert_eq!(f(b"{").expect_err("not JSON").code, Code::Parse);
    }
}

#[test]
fn file_hash_is_the_sha256_of_the_bytes() {
    // The SHA-256 of no bytes and of "abc" (FIPS 180-2, appendix B.1).
    assert_eq!(
        api::file_hash(b""),
        "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        api::file_hash(b"abc"),
        "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn compute_id_and_seal_give_each_valid_object_its_id() {
    for (name, bytes, id) in valid_objects() {
        assert_eq!(api::compute_id(&bytes).expect("parses"), id, "{name}");
        let sealed = api::seal(&bytes).expect("parses");
        let value = json::parse(sealed.as_bytes()).expect("sealed JSON");
        assert_eq!(text(&value, "id"), id, "{name}");
        // Sealed output is canonical: canonicalising it again changes nothing.
        assert_eq!(api::canonicalize(sealed.as_bytes()).expect("JSON"), sealed);
    }
    for f in [api::compute_id, api::seal] {
        assert_eq!(f(b"[").expect_err("not JSON").code, Code::Parse);
    }
}

#[test]
fn public_key_gives_each_seed_its_key() {
    let keys = load(&root().join("keys/public.json"));
    let keys = keys.as_object().expect("an object of keys");
    assert_eq!(keys.len(), 4);
    for (name, want) in keys {
        let seed = fs::read_to_string(root().join(format!("keys/{name}.seed"))).expect("seed");
        assert_eq!(
            api::public_key(&seed).expect("a seed"),
            want.as_str().expect("a key"),
            "{name}"
        );
    }
    assert_eq!(api::public_key("00").expect_err("short").code, Code::Usage);
}

#[test]
fn errors_display_their_code_and_detail() {
    assert_eq!(Code::Parse.to_string(), "E_PARSE");
    assert_eq!(Code::Usage.to_string(), "E_USAGE");
    let e = Error::new(Code::PrevOrder, "prev is later");
    assert_eq!(e.to_string(), "E_PREV_ORDER: prev is later");
}

#[test]
fn each_value_names_its_kind() {
    let kinds = [
        ("null", "null"),
        ("true", "boolean"),
        ("1", "number"),
        ("\"a\"", "string"),
        ("[]", "array"),
        ("{}", "object"),
    ];
    for (input, kind) in kinds {
        assert_eq!(json::parse(input.as_bytes()).expect("JSON").kind(), kind);
    }
}

#[test]
fn a_space_in_a_string_is_written_as_itself() {
    // Only characters below U+0020 are escaped as \u00XX; the space is the
    // first that is not.
    assert_eq!(
        api::canonicalize(b"\" \\u001f \\u0020\"").expect("JSON"),
        "\" \\u001f  \""
    );
}

#[test]
fn every_day_from_1600_to_2400_formats_as_it_parses() {
    // Day by day across two 400-year cycles and a year, with every leap
    // rule: 1600 and 2000 are leap years, 1700, 1900 and 2100 are not.
    let start = time::parse("1600-01-01T00:00:00Z").expect("a date").secs;
    let end = time::parse("2400-12-31T00:00:00Z").expect("a date").secs;
    let mut secs = start;
    let mut days = 0;
    while secs <= end {
        let text = time::format_secs(secs);
        assert_eq!(
            time::parse(&text).expect("formatted dates parse").secs,
            secs
        );
        secs += 86_400;
        days += 1;
    }
    // Two 400-year cycles of 146,097 days, and the leap year 2400.
    assert_eq!(days, 2 * 146_097 + 366);
    for leap in ["1600", "2000", "2024", "2400"] {
        assert!(
            time::parse(&format!("{leap}-02-29T00:00:00Z")).is_ok(),
            "{leap}"
        );
    }
    for common in ["1700", "1900", "2023", "2100"] {
        assert_eq!(
            time::parse(&format!("{common}-02-29T00:00:00Z")),
            Err(TimestampError::Calendar),
            "{common}"
        );
    }
    assert_eq!(time::format_secs(-1), "1969-12-31T23:59:59Z");
    assert_eq!(time::format_secs(951_782_400), "2000-02-29T00:00:00Z");
}

#[test]
fn each_fixed_place_of_a_timestamp_is_checked() {
    let good = "2026-11-20T05:12:44Z";
    assert!(time::matches_pattern(good));
    for i in 0..19 {
        let mut bytes = good.as_bytes().to_vec();
        // A digit where a separator belongs, or a letter where a digit does.
        bytes[i] = if bytes[i].is_ascii_digit() {
            b'x'
        } else {
            b'0'
        };
        let text = String::from_utf8(bytes).expect("ASCII");
        assert!(!time::matches_pattern(&text), "{text}");
        assert_eq!(time::parse(&text), Err(TimestampError::Pattern), "{text}");
    }
}

#[test]
fn a_month_s_last_day_parses_and_the_next_does_not() {
    for (last, next) in [
        ("2026-01-31", "2026-01-32"),
        ("2026-04-30", "2026-04-31"),
        ("2026-02-28", "2026-02-29"),
        ("2024-02-29", "2024-02-30"),
    ] {
        assert!(time::parse(&format!("{last}T00:00:00Z")).is_ok(), "{last}");
        assert_eq!(
            time::parse(&format!("{next}T00:00:00Z")),
            Err(TimestampError::Calendar),
            "{next}"
        );
    }
}

#[test]
fn each_field_of_a_timestamp_has_its_range() {
    let parse = |s: &str| time::parse(s);
    for good in [
        "2026-01-01T00:00:00Z",
        "2026-12-31T23:59:59Z",
        "2026-11-20T23:00:00Z",
        "2026-11-20T00:59:00Z",
        "2026-11-20T00:00:59Z",
    ] {
        assert!(parse(good).is_ok(), "{good}");
    }
    for bad in [
        "2026-00-10T00:00:00Z",
        "2026-13-10T00:00:00Z",
        "2026-11-00T00:00:00Z",
        "2026-11-20T24:00:00Z",
        "2026-11-20T00:60:00Z",
        "2026-11-20T00:00:60Z",
    ] {
        assert_eq!(parse(bad), Err(TimestampError::Calendar), "{bad}");
    }
}

#[test]
fn now_is_a_timestamp_after_this_crate_was_copied() {
    let now = time::now();
    let copied = time::parse("2026-12-16T00:00:00Z").expect("a date");
    assert!(time::parse(&now).expect("now parses") > copied, "{now}");
}

#[test]
fn nesting_counts_depth_not_siblings() {
    let deepest = format!("{}{}", "[".repeat(MAX_DEPTH), "]".repeat(MAX_DEPTH));
    assert!(json::parse(deepest.as_bytes()).is_ok());
    let deeper = format!("[{deepest}]");
    assert_eq!(
        json::parse(deeper.as_bytes()).expect_err("too deep").code,
        Code::Parse
    );
    // Siblings at one depth, empty or not, never add up to depth.
    for item in ["{}", "[]", "{\"a\":1}", "[1]"] {
        let many = format!("[{}]", vec![item; MAX_DEPTH * 2].join(","));
        assert!(json::parse(many.as_bytes()).is_ok(), "{item}");
        let inside = format!(
            "{}{many}{}",
            "[".repeat(MAX_DEPTH - 2),
            "]".repeat(MAX_DEPTH - 2)
        );
        assert!(json::parse(inside.as_bytes()).is_ok(), "{item}");
    }
}

#[test]
fn every_short_escape_reads_as_its_character() {
    let escapes = [
        ("\\\"", '"'),
        ("\\\\", '\\'),
        ("\\/", '/'),
        ("\\b", '\u{8}'),
        ("\\f", '\u{c}'),
        ("\\n", '\n'),
        ("\\r", '\r'),
        ("\\t", '\t'),
    ];
    for (escape, want) in escapes {
        let value = json::parse(format!("\"{escape}\"").as_bytes()).expect(escape);
        assert_eq!(value.as_str(), Some(want.to_string().as_str()), "{escape}");
    }
}

#[test]
fn a_hash_is_sha256_and_64_lowercase_hex_digits() {
    let hex = "0123456789abcdef".repeat(4);
    assert!(object::is_hash(&format!("sha256:{hex}")));
    // The right length with the wrong prefix, the right prefix with the
    // wrong length, and a digit out of range.
    assert!(!object::is_hash(&format!("sha512:{hex}")));
    assert!(!object::is_hash(&format!("sha256:{hex}0")));
    assert!(!object::is_hash(&format!("sha256:{}", &hex[1..])));
    assert!(!object::is_hash(&format!("sha256:{}", hex.to_uppercase())));
    assert!(!object::is_hash(&format!("sha256:{}g", &hex[1..])));
}

/// The first valid object vector, with `edit` applied, sealed again.
fn edited(edit: impl Fn(&mut Vec<(String, Value)>)) -> Vec<u8> {
    let (_, bytes, _) = valid_objects().remove(0);
    let Value::Object(mut members) = json::parse(&bytes).expect("JSON") else {
        panic!("an object");
    };
    edit(&mut members);
    api::seal(canon::canonicalize(&Value::Object(members)).as_bytes())
        .expect("seals")
        .into_bytes()
}

fn member<'a>(members: &'a mut [(String, Value)], key: &str) -> &'a mut Value {
    &mut members
        .iter_mut()
        .find(|(k, _)| k == key)
        .unwrap_or_else(|| panic!("{key}"))
        .1
}

#[test]
fn a_media_type_s_two_tokens_are_each_checked() {
    // Without inline content, which only application/json may carry.
    let with_type = |media_type: &str| {
        let media_type = media_type.to_owned();
        edited(move |members| {
            let Value::Object(content) = member(members, "content") else {
                panic!("content");
            };
            content.retain(|(k, _)| k != "inline");
            *member(content, "media_type") = Value::String(media_type.clone());
        })
    };
    for good in ["application/json", "text/plain", "0/x!#$&^_.+-9"] {
        assert!(object::check(&with_type(good)).is_ok(), "{good}");
    }
    for bad in [
        "Application/json",
        "application/Json",
        "applic ation/json",
        "application/js on",
        "-text/plain",
        "text/-plain",
        "text/",
        "/plain",
        "textplain",
    ] {
        let err = object::check(&with_type(bad)).expect_err(bad);
        assert_eq!(
            (err.code, err.detail.as_str()),
            (
                Code::Shape,
                "/content/media_type: must be a lowercase type/subtype"
            ),
            "{bad}"
        );
    }
}

#[test]
fn an_extension_key_is_a_name_and_a_version() {
    let with_ext = |key: &str| {
        let key = key.to_owned();
        edited(move |members| {
            members.push((
                "ext".to_owned(),
                Value::Object(vec![(key.clone(), Value::Object(Vec::new()))]),
            ));
        })
    };
    assert!(object::check(&with_ext("demo-profile.x/2")).is_ok());
    for bad in ["Demo/2", "demo_x/2", "demo/", "demo/2a", "demo", "-demo/2"] {
        let err = object::check(&with_ext(bad)).expect_err(bad);
        assert_eq!(err.code, Code::Shape, "{bad}");
    }
}

#[test]
fn a_store_counts_what_it_holds() {
    let mut store = Store::new();
    assert_eq!(store.len(), 0);
    assert!(store.is_empty());
    for (_, bytes, _) in valid_objects().into_iter().take(3) {
        store.insert(&bytes).expect("valid");
    }
    assert_eq!(store.len(), 3);
    assert!(!store.is_empty());
}

#[test]
fn a_prev_dated_at_the_same_instant_is_in_order() {
    let first = edited(|_| {});
    let first_id = text(&json::parse(&first).expect("JSON"), "id").to_owned();
    let first_at = text(&json::parse(&first).expect("JSON"), "at").to_owned();
    let second = edited(|members| {
        *member(members, "op") = Value::String("update".to_owned());
        *member(members, "at") = Value::String(first_at.clone());
        members.retain(|(k, _)| k != "prev");
        members.push((
            "prev".to_owned(),
            Value::Array(vec![Value::String(first_id.clone())]),
        ));
    });
    let mut store = Store::new();
    store.insert(&first).expect("valid");
    let checked = object::check(&second).expect("valid");
    assert_eq!(verify::check_prev(&checked, &store), Ok(()));
}

#[test]
fn a_text_member_must_not_be_empty() {
    for (outer, inner) in [("schema", "ref"), ("subject", "key"), ("actor", "id")] {
        let bytes = edited(|members| {
            let Value::Object(object) = member(members, outer) else {
                panic!("{outer}");
            };
            *member(object, inner) = Value::String(String::new());
        });
        let err = object::check(&bytes).expect_err(inner);
        assert_eq!(err.code, Code::Shape, "{outer}/{inner}");
        assert_eq!(err.detail, format!("/{outer}/{inner}: must not be empty"));
    }
}

mod bound;

/// Starts first, by its name: the time bound of tests/bound/mod.rs.
#[test]
fn a_bound_stops_a_run_that_hangs() {
    bound::start();
}
