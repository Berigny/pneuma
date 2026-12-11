//! T5 and T6 (spec section 2.6): records' walks and codes against
//! `records.json`, and the codes of every path at every citation count.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeMap;

use pneuma_codes::{decode, Code, CodeSet, NamedCode, Record, PLACE};
use pneuma_lattice::{Category, DictionaryName, Place, LATTICE_PROFILE, SLOTS};
use pneuma_walks::derive_walk;
use serde_json::{json, Value};

fn factors_json(d: &evidence_coordinate::Dictionary, c: &Code) -> Value {
    let f = decode(d, c).expect("a derived code decodes");
    Value::Array(
        f.iter()
            .map(|f| json!({"id": f.id, "exponent": f.exponent}))
            .collect(),
    )
}

#[test]
fn t5_every_record_gives_its_walks_and_codes() {
    let d = common::dictionaries();
    let records = common::read_json("records.json");
    let records = records["records"].as_array().unwrap();
    assert_eq!(records.len(), 24);
    for r in records {
        let name = r["name"].as_str().unwrap();
        let record = common::record_of(&r["record"]);
        let expect = &r["expect"];

        let walks = record.walks();
        let mut by_name = serde_json::Map::new();
        let mut primes = serde_json::Map::new();
        for (n, _, walk) in &walks {
            by_name.insert(
                n.clone(),
                json!(walk.iter().map(|s| s.to_string()).collect::<Vec<_>>()),
            );
            primes.insert(
                n.clone(),
                json!(walk.iter().map(|s| s.prime()).collect::<Vec<_>>()),
            );
        }
        assert_eq!(Value::Object(by_name), expect["walks"], "{name}: walks");
        assert_eq!(Value::Object(primes), expect["primes"], "{name}: primes");

        let codes = record.codes(d).expect("codes");
        let want = expect["codes"].as_array().unwrap();
        assert_eq!(codes.len(), want.len(), "{name}: number of codes");
        for (got, want) in codes.iter().zip(want) {
            assert_eq!(got.name, want["name"], "{name}");
            assert_eq!(got.profile, want["profile"], "{name}");
            assert_eq!(got.dictionary, want["dictionary"], "{name}");
            assert_eq!(got.coordinate.as_str(), want["coordinate"], "{name}");
            assert_eq!(got.coordinate.bits(), want["bits"], "{name}");
            let dict = d.by_profile(&got.profile).unwrap();
            assert_eq!(dict.id(), got.dictionary);
            assert_eq!(
                factors_json(dict, &got.coordinate),
                want["facets"],
                "{name}: facets"
            );
        }
        // coordinate/0's check of each walk's facets against its codes.
        for (n, place, walk) in &walks {
            for c in codes.iter().filter(|c| c.name == *n) {
                let holder = DictionaryName::from_profile(&c.profile).unwrap();
                let facets: Vec<String> = walk
                    .iter()
                    .filter(|s| DictionaryName::holding(s.category) == holder)
                    .map(|s| s.facet())
                    .collect();
                let dict = d.get(holder).unwrap();
                assert_eq!(
                    dict.check(&facets, c.coordinate.as_str()),
                    Ok(()),
                    "{name} {n}"
                );
                assert!(DictionaryName::on_path(place.category()).contains(&holder));
            }
        }
    }
}

#[test]
fn stopped_records_carry_every_code_on_their_path() {
    let d = common::dictionaries();
    let record = Record {
        place: Place::parse("b12-s3-s5").unwrap(),
        citations: 2,
        constraint: true,
        adaptation: false,
        also: vec![Place::parse("b6").unwrap()],
    };
    let codes = record.codes(d).unwrap();
    let got: Vec<(&str, &str, &str)> = codes
        .iter()
        .map(|c| (c.name.as_str(), c.profile.as_str(), c.coordinate.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("place", LATTICE_PROFILE, "10"),
            ("place", "pneuma-kinds-b12/0", "1"),
            ("place", "pneuma-kinds-b12-s3/0", "1"),
            ("also-b6", LATTICE_PROFILE, "10"),
        ]
    );
}

/// "Also" entries are a set (spec section 2.2): a repeated entry counts
/// once and order does not matter, so (name, profile) is unique across a
/// record's codes and each name holds one tagged form per dictionary on its
/// path.
#[test]
fn a_repeated_also_entry_counts_once() {
    let d = common::dictionaries();
    let p = |a: &str| Place::parse(a).unwrap();
    let record = |also: Vec<Place>| Record {
        place: p("b1"),
        citations: 0,
        constraint: true,
        adaptation: true,
        also,
    };
    let once = record(vec![p("b6"), p("b12-s3")]).codes(d).unwrap();
    for also in [
        vec![p("b6"), p("b6"), p("b12-s3")],
        vec![p("b12-s3"), p("b6"), p("b12-s3"), p("b6")],
    ] {
        let r = record(also);
        assert_eq!(r.codes(d).unwrap(), once);
        let names: Vec<String> = r.walks().into_iter().map(|(n, _, _)| n).collect();
        assert_eq!(names, ["place", "also-b6", "also-b12-s3"]);
    }
    let mut pairs: Vec<(&str, &str)> = once
        .iter()
        .map(|c| (c.name.as_str(), c.profile.as_str()))
        .collect();
    let n = pairs.len();
    pairs.sort();
    pairs.dedup();
    assert_eq!(pairs.len(), n, "(name, profile) repeats");
    assert_eq!(n, 4);
    let set = CodeSet::from_codes(&once);
    assert_eq!(set.get("also-b6").map(<[_]>::len), Some(1));
    assert_eq!(set.get("also-b12-s3").map(<[_]>::len), Some(2));
}

fn every_place() -> Vec<Place> {
    let mut out = Vec::new();
    for b in 1..=26 {
        let block = Category::block(b).unwrap();
        out.push(block);
        for s in 1..=SLOTS {
            let k = block.kind(s).unwrap();
            out.push(k);
            out.extend((1..=SLOTS).map(|t| k.kind(t).unwrap()));
        }
    }
    out.into_iter().map(|c| Place::new(c).unwrap()).collect()
}

/// The walk's facets by dictionary, each with how often the walk visits it.
fn walk_counts(
    place: Place,
    k: u32,
    constraint: bool,
    adaptation: bool,
) -> BTreeMap<String, BTreeMap<String, u32>> {
    let mut out: BTreeMap<String, BTreeMap<String, u32>> = BTreeMap::new();
    for n in DictionaryName::on_path(place.category()) {
        out.entry(n.profile()).or_default();
    }
    for s in derive_walk(place, k, constraint, adaptation) {
        *out.entry(DictionaryName::holding(s.category).profile())
            .or_default()
            .entry(s.facet())
            .or_default() += 1;
    }
    out
}

fn check_codes(codes: &[NamedCode], want: &BTreeMap<String, BTreeMap<String, u32>>) -> u64 {
    let d = common::dictionaries();
    assert_eq!(codes.len(), want.len());
    let mut max_bits = 0;
    for c in codes {
        assert_eq!(c.name, PLACE);
        let dict = d.by_profile(&c.profile).unwrap();
        let back: BTreeMap<String, u32> = decode(dict, &c.coordinate)
            .expect("decodes")
            .into_iter()
            .map(|f| (f.id, f.exponent))
            .collect();
        assert_eq!(&back, &want[&c.profile], "{}", c.coordinate);
        assert!(c.coordinate.bits() <= 1024);
        max_bits = max_bits.max(c.coordinate.bits());
    }
    max_bits
}

/// T6 over every path (18,278), every citation count from 0 to 20, and the
/// three item states. The release build runs it in full (about 7 s; CI runs
/// it); a debug build would take about half a minute, so it checks every
/// path at the counts 0, 1, 16 and 20 only.
#[test]
fn t6_every_path_encodes_and_decodes_back_to_its_walk() {
    let d = common::dictionaries();
    let counts: Vec<u32> = if cfg!(debug_assertions) {
        vec![0, 1, 16, 20]
    } else {
        (0..=20).collect()
    };
    let places = every_place();
    assert_eq!(places.len(), 18_278);
    let mut largest: Option<(u64, Code, Place, u32)> = None;
    for &place in &places {
        // Stopped: no constraint item (the adaptation item does not matter), or a
        // constraint item and no adaptation item.
        for (constraint, adaptation) in [(false, true), (true, false)] {
            let record = Record {
                place,
                citations: 5,
                constraint,
                adaptation,
                also: vec![],
            };
            let codes = record.codes(d).unwrap();
            check_codes(&codes, &walk_counts(place, 5, constraint, adaptation));
            let want = if constraint { "10" } else { "5" };
            assert_eq!(codes[0].coordinate.as_str(), want);
            assert!(codes[1..].iter().all(|c| c.coordinate.as_str() == "1"));
        }
        for &k in &counts {
            let record = Record {
                place,
                citations: k,
                constraint: true,
                adaptation: true,
                also: vec![],
            };
            let codes = record.codes(d).unwrap();
            check_codes(&codes, &walk_counts(place, k, true, true));
            let lattice = &codes[0].coordinate;
            let bits = lattice.bits();
            if largest.as_ref().is_none_or(|(b, ..)| bits > *b) {
                largest = Some((bits, lattice.clone(), place, k));
            }
        }
    }
    let (bits, code, place, k) = largest.unwrap();
    assert_eq!(bits, 194);
    assert_eq!(
        code.as_str(),
        "13207292023030205732745883381584504824830361771672278794240"
    );
    // The first place reached with that code, in path order: a kind of
    // trio 26 at 16 citations or more.
    assert_eq!((place.to_string(), k), ("b26-s1".to_string(), 16));
}
