//! Every case of `spikes/vectors/screen/cases.json` through the crate.

mod common;

use std::collections::BTreeMap;

use common::*;
use pneuma_screen::{leftovers, redact, scan, scan_without, Class, Hit, Pattern};
use serde_json::Value;

fn class_by_name(name: &str) -> Class {
    Class::ALL
        .iter()
        .copied()
        .find(|c| c.name() == name)
        .unwrap_or_else(|| panic!("no class {name}"))
}

fn pattern_by_name(name: &str) -> Pattern {
    Pattern::ALL
        .iter()
        .copied()
        .find(|p| p.name() == name)
        .unwrap_or_else(|| panic!("no pattern {name}"))
}

fn expected_hits(arr: &Value) -> Vec<Hit> {
    arr.as_array()
        .expect("hits array")
        .iter()
        .map(|h| Hit {
            class: class_by_name(h["class"].as_str().expect("class")),
            start: count(&h["start"]),
            end: count(&h["end"]),
        })
        .collect()
}

fn expected_counts(obj: &Value) -> BTreeMap<Class, u32> {
    common::counts(obj)
}

/// The bytes a hit's slice stands for (contract 1.9): a slice with an
/// escape in it is a JSON string's, decoded; a `secret-assign` hit after a
/// quote is a quoted value, given a name; any other slice is itself.
fn map_back(input: &[u8], h: &Hit) -> Vec<u8> {
    let slice = &input[h.start..h.end];
    if slice.contains(&b'\\') {
        let quoted = [b"\"", slice, b"\""].concat();
        let s: String = serde_json::from_slice(&quoted).expect("a JSON string's contents");
        return s.into_bytes();
    }
    if h.class == Class::SecretAssign && h.start > 0 && matches!(input[h.start - 1], b'"' | b'\'') {
        return [b"key=", slice].concat();
    }
    slice.to_vec()
}

#[test]
fn every_case() {
    for case in cases() {
        let n = name(&case);
        let input = bytes(&case["input"]["bytes"]);
        let expect = &case["expect"];

        if let Some(hits) = expect.get("hits") {
            let got = scan(&input);
            assert_eq!(got, expected_hits(hits), "{n}: scan hits");

            // Offsets map back: each hit's slice scans as exactly that class
            // (contract 1.9).
            for h in &got {
                let slice = map_back(&input, h);
                let slice = &slice[..];
                let back = scan(slice);
                assert_eq!(back.len(), 1, "{n}: hit slice scans to {} hits", back.len());
                assert_eq!(back[0].class, h.class, "{n}: hit slice class");
                assert_eq!(back[0].start, 0, "{n}: hit slice start");
                assert_eq!(back[0].end, slice.len(), "{n}: hit slice end");
            }
        }

        if let Some(without) = expect.get("without") {
            for (name, want) in without.as_object().expect("without object") {
                let p = pattern_by_name(name);
                let got = scan_without(&input, p);
                assert_eq!(
                    got.len(),
                    count(want),
                    "{n}: scan_without({name}) got {} want {}",
                    got.len(),
                    count(want)
                );
            }
        }

        if let Some(red) = expect.get("redacted") {
            let got = redact(&input);
            assert_eq!(got.bytes, bytes(&red["bytes"]), "{n}: redacted bytes");
            assert_eq!(
                got.counts,
                expected_counts(&red["counts"]),
                "{n}: redacted counts"
            );
            assert_eq!(got.passes, count(&red["passes"]) as u32, "{n}: passes");
            assert_eq!(
                got.fixed,
                red["fixed"].as_bool().expect("fixed"),
                "{n}: fixed"
            );
        }

        if let Some(left) = expect.get("leftovers") {
            let got = leftovers(&input);
            assert_eq!(got, expected_counts(left), "{n}: leftovers");
        }
    }
}

#[test]
fn scan_without_all_returns_empty() {
    for case in cases() {
        let input = bytes(&case["input"]["bytes"]);
        assert!(
            scan_without(&input, Pattern::All).is_empty(),
            "{}",
            name(&case)
        );
    }
}

#[test]
fn every_hit_changes_without_its_class() {
    for case in cases() {
        let n = name(&case);
        let Some(hits) = case["expect"].get("hits") else {
            continue;
        };
        let input = bytes(&case["input"]["bytes"]);
        for h in expected_hits(hits) {
            let p = match h.class {
                Class::PrivateKey => Pattern::PrivateKey,
                Class::ProviderKey => Pattern::ProviderKey,
                Class::UrlUserinfo => Pattern::UrlUserinfo,
                Class::Bearer => Pattern::Bearer,
                Class::Jwt => Pattern::Jwt,
                Class::SecretAssign => Pattern::SecretAssign,
            };
            let got = scan_without(&input, p);
            assert!(
                got.iter().all(|x| x.class != h.class),
                "{n}: scan_without still finds {}",
                h.class.name()
            );
        }
    }
}

// Per-case tests used by the hand-mutant list.

#[test]
fn s1_private_key_hit() {
    let case = case_named("S1-private-key-hit");
    assert_eq!(
        scan(&bytes(&case["input"]["bytes"])),
        expected_hits(&case["expect"]["hits"])
    );
}

#[test]
fn s3_provider_key_hit() {
    let case = case_named("S3-provider-key-hit");
    assert_eq!(
        scan(&bytes(&case["input"]["bytes"])),
        expected_hits(&case["expect"]["hits"])
    );
}

#[test]
fn s5_url_userinfo_hit() {
    let case = case_named("S5-url-userinfo-hit");
    assert_eq!(
        scan(&bytes(&case["input"]["bytes"])),
        expected_hits(&case["expect"]["hits"])
    );
}

#[test]
fn s7_bearer_hit() {
    let case = case_named("S7-bearer-hit");
    assert_eq!(
        scan(&bytes(&case["input"]["bytes"])),
        expected_hits(&case["expect"]["hits"])
    );
}

#[test]
fn s9_jwt_hit() {
    let case = case_named("S9-jwt-hit");
    assert_eq!(
        scan(&bytes(&case["input"]["bytes"])),
        expected_hits(&case["expect"]["hits"])
    );
}

#[test]
fn s11_secret_assign_hit() {
    let case = case_named("S11-secret-assign-hit");
    assert_eq!(
        scan(&bytes(&case["input"]["bytes"])),
        expected_hits(&case["expect"]["hits"])
    );
}

#[test]
fn s2_private_key_mismatch_is_no_hit() {
    let case = case_named("S2-private-key-mismatch");
    assert!(scan(&bytes(&case["input"]["bytes"])).is_empty());
}

#[test]
fn s4_provider_key_short_is_no_hit() {
    let case = case_named("S4-provider-key-short");
    assert!(scan(&bytes(&case["input"]["bytes"])).is_empty());
}

#[test]
fn s6_url_userinfo_no_password_is_no_hit() {
    let case = case_named("S6-url-userinfo-no-password");
    assert!(scan(&bytes(&case["input"]["bytes"])).is_empty());
}

#[test]
fn s8_bearer_short_is_no_hit() {
    let case = case_named("S8-bearer-short");
    assert!(scan(&bytes(&case["input"]["bytes"])).is_empty());
}

#[test]
fn s10_jwt_miss_is_no_hit() {
    let case = case_named("S10-jwt-miss");
    assert!(scan(&bytes(&case["input"]["bytes"])).is_empty());
}

#[test]
fn s12_secret_assign_short_is_no_hit() {
    let case = case_named("S12-secret-assign-short");
    assert!(scan(&bytes(&case["input"]["bytes"])).is_empty());
}

// Screen v2 (contract section 5), each form against its own case for the
// hand-mutant list.

fn hits_as_expected(name: &str) {
    let case = case_named(name);
    let got = scan(&bytes(&case["input"]["bytes"]));
    assert!(!got.is_empty(), "{name}: no hit");
    assert_eq!(got, expected_hits(&case["expect"]["hits"]), "{name}");
}

#[test]
fn s57_quoted_key_in_json() {
    hits_as_expected("S57-quoted-key-in-json");
}

#[test]
fn s59_names_in_any_case() {
    hits_as_expected("S59-names-in-any-case");
}

#[test]
fn s60_indented_private_key() {
    hits_as_expected("S60-indented-private-key");
}

#[test]
fn s61_escaped_private_key_in_json() {
    hits_as_expected("S61-escaped-private-key-in-json");
}

#[test]
fn s63_provider_key_164() {
    hits_as_expected("S63-provider-key-164");
}
