//! T7 (spec section 2.6): design section 3's queries over `records.json`,
//! computed only with `divides` on decimal strings. Also the factor rows
//! that answer them in an index, against exact division.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::{BTreeMap, BTreeSet};

use pneuma_codes::{Code, FactorIndex, NamedCode, Query, TaggedError, PLACE};
use pneuma_lattice::{Category, DictionaryName, Mode, LATTICE_PROFILE};
use serde_json::{json, Value};

fn records() -> BTreeMap<String, Vec<NamedCode>> {
    let d = common::dictionaries();
    let all = common::read_json("records.json");
    all["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let codes = common::record_of(&r["record"]).codes(d).unwrap();
            (r["name"].as_str().unwrap().to_string(), codes)
        })
        .collect()
}

fn query_of(q: &Value) -> Query {
    let category = || Category::parse(q["category"].as_str().unwrap()).unwrap();
    match q["query"].as_str().unwrap() {
        "under" => Query::Under(category()),
        "exactly-at" => Query::ExactlyAt(category()),
        "cites-at-least" => Query::CitesAtLeast(q["k"].as_u64().unwrap() as u32),
        "includes" => Query::Includes(Mode::from_name(q["mode"].as_str().unwrap()).unwrap()),
        other => panic!("unknown query {other}"),
    }
}

fn strings(codes: &[Code]) -> Vec<&str> {
    codes.iter().map(Code::as_str).collect()
}

#[test]
fn t7_every_query_gives_its_answer() {
    let d = common::dictionaries();
    let records = records();
    let queries = common::read_json("queries.json");
    let queries = queries["queries"].as_array().unwrap();
    assert_eq!(queries.len(), 34);
    for q in queries {
        let label = format!("{} {} {}", q["record"], q["query"], q);
        let query = query_of(q);
        let test = query.test(d).unwrap();
        // The test spelled out as codes, as the vector writes it.
        let want = &q["test"];
        assert_eq!(test.dictionary.profile(), want["dictionary"], "{label}");
        let mut spelled = json!({"dictionary": test.dictionary.profile()});
        if !test.divides.is_empty() {
            spelled["divides"] = json!(strings(&test.divides));
        }
        if !test.does_not_divide.is_empty() {
            spelled["does_not_divide"] = json!(strings(&test.does_not_divide));
        }
        if !test.any_divides.is_empty() {
            spelled["any_divides"] = json!(strings(&test.any_divides));
            spelled["codes"] = json!("place and also lattice codes");
        }
        assert_eq!(&spelled, want, "{label}");
        let codes = &records[q["record"].as_str().unwrap()];
        assert_eq!(
            query.holds(d, codes).unwrap(),
            q["expect"].as_bool().unwrap(),
            "{label}"
        );
    }
}

#[test]
fn under_and_exactly_at_read_the_place_not_also() {
    let d = common::dictionaries();
    let records = records();
    let actions = Category::block(6).unwrap();
    let r = &records["text-also-actions"];
    assert!(!Query::Under(actions).holds(d, r).unwrap());
    assert!(!Query::ExactlyAt(actions).holds(d, r).unwrap());
    assert!(Query::Includes(Mode::Actions).holds(d, r).unwrap());
    // The other way round: placed at Actions, also at Text. The also code
    // would refuse "under Actions" if it were read; it is not.
    let text = Category::block(1).unwrap();
    let r = pneuma_codes::Record {
        place: pneuma_lattice::Place::new(actions).unwrap(),
        citations: 1,
        constraint: true,
        adaptation: true,
        also: vec![pneuma_lattice::Place::new(text).unwrap()],
    }
    .codes(d)
    .unwrap();
    assert_eq!(r.len(), 2);
    assert!(Query::Under(actions).holds(d, &r).unwrap());
    assert!(Query::ExactlyAt(actions).holds(d, &r).unwrap());
    assert!(!Query::Under(text).holds(d, &r).unwrap());
    assert!(!Query::ExactlyAt(text).holds(d, &r).unwrap());
    assert!(Query::Includes(Mode::Text).holds(d, &r).unwrap());
    // Cites at least 0 holds for every record, stopped ones included; at
    // least 17 for none (spec section 7, item 6).
    for codes in records.values() {
        assert!(Query::CitesAtLeast(0).holds(d, codes).unwrap());
        assert!(!Query::CitesAtLeast(17).holds(d, codes).unwrap());
    }
    // 11^296 has 1,024 bits; 11^297 is past 2^1024, so the query itself is
    // out of range.
    assert!(Query::CitesAtLeast(296).test(d).is_ok());
    assert_eq!(
        Query::CitesAtLeast(297).test(d),
        Err(evidence_coordinate::Error::Range)
    );
}

/// An index of every record in `records.json` plus derived records at each
/// block, answering every query code both ways.
#[test]
fn factor_rows_answer_as_exact_division_does() {
    let d = common::dictionaries();
    let mut index: FactorIndex<String> = FactorIndex::new();
    let mut all = records();
    for b in 1..=26u8 {
        for k in [0, 3, 16] {
            let place =
                pneuma_lattice::Place::new(Category::block(b).unwrap().kind(b).unwrap()).unwrap();
            let record = pneuma_codes::Record {
                place,
                citations: k,
                constraint: true,
                adaptation: k != 3 || b % 2 == 0,
                also: vec![],
            };
            all.insert(format!("b{b}-k{k}"), record.codes(d).unwrap());
        }
    }
    for (name, codes) in &all {
        index.insert(d, name.clone(), codes).unwrap();
    }
    // Every query code of every query kind, over every category used.
    let mut queries: BTreeSet<(String, String)> = BTreeSet::new();
    for codes in all.values() {
        for c in codes {
            let dict = d.by_profile(&c.profile).unwrap();
            for f in dict.decode(c.coordinate.as_str()).unwrap() {
                let one = dict.encode([&f.id]).unwrap();
                queries.insert((c.profile.clone(), one));
                let all_of_it = dict.encode((0..f.exponent).map(|_| f.id.as_str())).unwrap();
                queries.insert((c.profile.clone(), all_of_it));
            }
            queries.insert((c.profile.clone(), c.coordinate.to_string()));
        }
    }
    queries.insert((LATTICE_PROFILE.to_string(), "1".to_string()));
    queries.insert((
        LATTICE_PROFILE.to_string(),
        "505447028499293771".to_string(),
    ));
    let mut nonempty = 0;
    for (profile, q) in &queries {
        for name in index.names(profile) {
            let rows = index.query(d, profile, &name, q).unwrap();
            let division = index.query_by_division(d, profile, &name, q).unwrap();
            assert_eq!(rows, division, "{profile} {name} {q}");
            nonempty += usize::from(!rows.is_empty());
        }
    }
    assert!(nonempty > 100);
    // A profile's names are the names its codes were stored under, and no
    // other profile's.
    let mut names: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for codes in all.values() {
        for c in codes {
            names.entry(&c.profile).or_default().insert(c.name.clone());
        }
    }
    assert!(names.len() > 1);
    for (profile, want) in &names {
        assert_eq!(&index.names(profile), want, "{profile}");
    }
    assert!(index.names("pneuma-kinds-b0/0").is_empty());
    // "1" finds every object with a code of that name, "1" codes included.
    let ones = index.query(d, "pneuma-kinds-b12/0", PLACE, "1").unwrap();
    assert!(ones.contains("stopped-in-a-kind"));
    assert!(ones.contains("kind-b12-s3"));
    // A query that does not decode is its decode error, never an empty
    // result.
    use evidence_coordinate::Error;
    for (q, err) in [
        ("1741", Error::UnknownFactor),
        ("0", Error::Syntax),
        ("037", Error::Syntax),
    ] {
        assert_eq!(
            index.query(d, LATTICE_PROFILE, PLACE, q),
            Err(TaggedError::Decode(err.clone()))
        );
        assert_eq!(
            index.query_by_division(d, LATTICE_PROFILE, PLACE, q),
            Err(TaggedError::Decode(err))
        );
    }
    assert_eq!(
        index.query(d, "pneuma-kinds-b0/0", PLACE, "1"),
        Err(TaggedError::UnknownDictionary)
    );
}

#[test]
fn factor_rows_hold_valid_rows_only() {
    let d = common::dictionaries();
    let records = records();
    let mut index: FactorIndex<&str> = FactorIndex::new();
    index
        .insert(d, "uncited-text", &records["uncited-text"])
        .unwrap();
    let rows: Vec<(u32, u32)> = index
        .factor_rows()
        .iter()
        .map(|r| (r.prime, r.exponent))
        .collect();
    assert_eq!(
        rows,
        [(2, 1), (3, 1), (5, 1), (13, 1), (31, 1), (37, 1), (41, 1)]
    );
    assert_eq!(index.object_rows().len(), 1);
    assert_eq!(index.object_rows()[0].coordinate.as_str(), "18340530");

    // A code that does not decode under its dictionary stores nothing of the
    // object: here a lattice code tagged as a kinds code.
    let kinds = d
        .get(DictionaryName::from_profile("pneuma-kinds-b12/0").unwrap())
        .unwrap();
    let mut bad = records["kind-b12-s3"].clone();
    bad[1].coordinate = Code::parse("5").unwrap();
    assert_eq!(bad[1].dictionary, kinds.id());
    let err = index.insert(d, "bad", &bad).unwrap_err();
    assert_eq!(err.reason(), "P_COORDINATE_UNKNOWN_FACTOR");
    let mut wrong_profile = records["kind-b12-s3"].clone();
    wrong_profile[1].profile = LATTICE_PROFILE.to_string();
    assert_eq!(
        index.insert(d, "bad", &wrong_profile),
        Err(TaggedError::ProfileMismatch)
    );
    let mut unknown = records["kind-b12-s3"].clone();
    unknown[0].dictionary = "sha256:0000".to_string();
    assert_eq!(
        index.insert(d, "bad", &unknown),
        Err(TaggedError::UnknownDictionary)
    );
    assert!(index.object_rows().iter().all(|r| r.object != "bad"));
    assert!(index.factor_rows().iter().all(|r| r.object != "bad"));
    // Storing again replaces, and removing removes.
    index
        .insert(d, "uncited-text", &records["one-citation-text-actions"])
        .unwrap();
    assert_eq!(index.object_rows()[0].coordinate.as_str(), "54263996366580");
    index.remove(&"uncited-text");
    assert!(index.object_rows().is_empty() && index.factor_rows().is_empty());
}
