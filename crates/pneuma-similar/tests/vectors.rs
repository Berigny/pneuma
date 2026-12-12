//! Every case of `spikes/vectors/similar/` through the crate (contract,
//! "Cases"): the test model's words, buckets, counts and version, exact
//! hundredths, the index file, and searches with their ties, floors,
//! limits and notices.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use common::*;
use pneuma_similar::{
    bucket, hundredths, words, Hundredths, ModelError, SimilarIndex, SimilarityModel, TestModel,
    LIMIT, MAX_WORDS,
};
use serde_json::Value;

fn floor(v: &Value) -> Hundredths {
    Hundredths::new(small(v)).expect("a floor of at most 100")
}

fn model_case(case: &Value) {
    let n = name(case);
    let input = &case["input"];
    let expect = &case["expect"];
    if n.starts_with("L1-") {
        let m = model(&input["max_words"]);
        assert_eq!(m.version().as_str(), expect["version"], "{n}");
        assert_eq!(m.version().hash(), expect["hash"], "{n}");
    } else if n.starts_with("L2-") || n.starts_with("L3-") {
        let t = text(&input["text"]);
        let want: Vec<(String, usize)> = expect["words"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| (text(&w["text"]), usize::from(small(&w["bucket"]))))
            .collect();
        let got: Vec<(String, usize)> = words(&t)
            .into_iter()
            .map(|w| {
                let b = bucket(&w);
                (w, b)
            })
            .collect();
        assert_eq!(got, want, "{n}");
        let e = TestModel::new().vector(&t).unwrap();
        assert_eq!(e.counts(), counts(&expect["counts"]), "{n}");
    } else if n.starts_with("L4-") {
        let m = model(&input["max_words"]);
        let want = model_error(case["error"].as_str().unwrap());
        assert_eq!(m.vector(&text(&input["text"])), Err(want), "{n}");
    } else if n.starts_with("L5-") {
        let m = model(&input["max_words"]);
        let e = m.vector(&text(&input["text"])).unwrap();
        assert_eq!(e.counts(), counts(&expect["counts"]), "{n}");
    } else if n.starts_with("L6-") {
        let (a, b) = (entry(&input["a_counts"]), entry(&input["b_counts"]));
        let want = small(&expect["hundredths"]);
        assert_eq!(hundredths(&a, &b).get(), want, "{n}");
        assert_eq!(hundredths(&b, &a).get(), want, "{n} reversed");
    } else if n.starts_with("L7-") {
        let m = TestModel::new();
        let a = m.vector(&text(&input["a"])).unwrap();
        let b = m.vector(&text(&input["b"])).unwrap();
        assert_eq!(
            hundredths(&a, &b).get(),
            small(&expect["hundredths"]),
            "{n}"
        );
    } else if n.starts_with("L8-") {
        let mut items = entries(&input["entries"]).into_iter();
        let (index, skipped) = SimilarIndex::build(&TestModel::new(), &mut items).unwrap();
        assert!(skipped.is_empty(), "{n}");
        let want = hex_bytes(&expect["file"]);
        assert_eq!(index.to_bytes(), want, "{n}");
        assert_eq!(
            SimilarIndex::from_bytes(&want).unwrap(),
            index,
            "{n} read back"
        );
    } else {
        panic!("model.json: no case family for {n}");
    }
}

fn entries(v: &Value) -> Vec<(String, String)> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|e| (e["id"].as_str().unwrap().to_owned(), text(&e["text"])))
        .collect()
}

fn ties_case(case: &Value) {
    let n = name(case);
    let input = &case["input"];
    let expect = &case["expect"];
    assert!(
        ["L9-", "L10-", "L11-", "L12-", "L13-", "L14-", "L15-", "L16-"]
            .iter()
            .any(|p| n.starts_with(p)),
        "ties.json: no case family for {n}"
    );
    let built_by = model(&input["max_words"]);
    let asked_by = if input["query_max_words"].is_null() {
        built_by
    } else {
        model(&input["query_max_words"])
    };
    let mut items = entries(&input["entries"]).into_iter();
    let (index, skipped) = SimilarIndex::build(&built_by, &mut items).unwrap();
    let want_skipped: Vec<(String, ModelError)> = expect["skipped"]
        .as_array()
        .map(|s| {
            s.iter()
                .map(|x| {
                    (
                        x["id"].as_str().unwrap().to_owned(),
                        model_error(x["error"].as_str().unwrap()),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(skipped, want_skipped, "{n}");
    let got = index.query(
        &asked_by,
        &text(&input["query"]),
        floor(&input["floor"]),
        small(&input["limit"]),
    );
    let want_hits: Vec<(String, u8)> = expect["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| {
            (
                h["id"].as_str().unwrap().to_owned(),
                small(&h["hundredths"]),
            )
        })
        .collect();
    let got_hits: Vec<(String, u8)> = got
        .hits
        .iter()
        .map(|(id, h)| (id.clone(), h.get()))
        .collect();
    assert_eq!(got_hits, want_hits, "{n}");
    assert_eq!(
        got.notice.map(|x| x.code()),
        expect["notice"].as_str(),
        "{n}"
    );
    assert_eq!(
        got.notice.and_then(|x| x.why()).map(ModelError::code),
        expect["why"].as_str(),
        "{n}"
    );
    // Without a notice, the query is the search of the query's entry.
    if got.notice.is_none() {
        let q = asked_by.vector(&text(&input["query"])).unwrap();
        let searched = index.search(&q, floor(&input["floor"]), small(&input["limit"]));
        assert_eq!(searched, got.hits, "{n}");
    }
}

#[test]
fn every_model_case() {
    let all = cases("model.json");
    assert!(all.len() >= 30);
    for case in &all {
        model_case(case);
    }
}

#[test]
fn every_ties_case() {
    let all = cases("ties.json");
    assert!(all.len() >= 15);
    for case in &all {
        ties_case(case);
    }
}

#[test]
fn the_error_codes_are_the_contracts() {
    let codes: Vec<&str> = ModelError::ALL.iter().map(|e| e.code()).collect();
    assert_eq!(codes, ["too-many-words", "unavailable"]);
    assert_eq!(ModelError::TooManyWords.to_string(), "too-many-words");
    assert_eq!(ModelError::Unavailable.to_string(), "unavailable");
}

#[test]
fn the_default_limit_and_model() {
    assert_eq!(LIMIT, 5);
    assert_eq!(MAX_WORDS, 1 << 24);
    assert_eq!(TestModel::default(), TestModel::new());
    assert_eq!(TestModel::new().max_words(), MAX_WORDS);
    assert_eq!(
        TestModel::with_max_words(MAX_WORDS).map(TestModel::max_words),
        Some(MAX_WORDS)
    );
    assert_eq!(TestModel::with_max_words(MAX_WORDS + 1), None);
    assert_eq!(
        TestModel::with_max_words(0).map(TestModel::max_words),
        Some(0)
    );
}
