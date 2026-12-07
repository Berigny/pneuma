//! The contract's tables against the crate (docs/contracts/match.md):
//! section 2.1's steps, the Ablation and Code tables, removal of every
//! part, the view's version and the Unicode version.

mod common;

use common::*;
use pneuma_match::{
    citations, citations_without, text_view, text_view_without, CitationRule, MatchError, Norm,
    NormStep, ViewRule, TEXT_VIEW_VERSION, UNICODE_VERSION,
};
use serde_json::Value;

#[test]
fn the_step_table_is_the_crates() {
    let rows = table(&contract(), "Step");
    let names: Vec<&str> = rows.iter().map(|r| code(&r[0])).collect();
    let steps: Vec<&str> = NormStep::ALL.iter().map(|s| s.name()).collect();
    assert_eq!(names, steps);
    for (row, step) in rows.iter().zip(NormStep::ALL) {
        assert_eq!(NormStep::from_name(step.name()), Some(step));
        for (column, n) in [(2, Norm::Compare), (3, Norm::Witness)] {
            let applies = n.steps().contains(&step);
            assert_eq!(
                row[column],
                if applies { "yes" } else { "no" },
                "{}",
                step.name()
            );
        }
    }
    assert_eq!(NormStep::from_name("nfc"), None);
}

/// What removing a part does to a case: the case's outcome with the part
/// left out, as the vectors would write it.
fn removed(part: &str, case: &Value) -> (Value, Value) {
    let input = &case["input"];
    if let Some(step) = NormStep::ALL.into_iter().find(|s| s.name() == part) {
        if let Some(t) = input.get("text") {
            let n = norm(&input["norm"]);
            let t = text(t);
            return (Value::from(n.apply(&t)), Value::from(n.without(&t, step)));
        }
        let (a, b) = (text(&input["a"]), text(&input["b"]));
        return (
            Value::from(pneuma_match::witness_equal(&a, &b)),
            Value::from(Norm::Witness.without(&a, step) == Norm::Witness.without(&b, step)),
        );
    }
    if let Some(rule) = CitationRule::ALL.into_iter().find(|r| r.name() == part) {
        let reply = text(&input["reply"]);
        return (
            Value::from(citations(&reply)),
            Value::from(citations_without(&reply, rule)),
        );
    }
    let rule = ViewRule::ALL
        .into_iter()
        .find(|r| r.name() == part)
        .unwrap_or_else(|| panic!("{part} is no part"));
    let owned = parts(&input["parts"]);
    let parts = borrowed(&owned);
    (
        Value::from(text_view(&parts)),
        Value::from(text_view_without(&parts, rule)),
    )
}

#[test]
fn the_ablation_table_is_the_crates_and_each_part_changes_its_case() {
    let rows = table(&contract(), "Part");
    let mut want: Vec<(&str, &str, &str)> = Vec::new();
    want.extend(
        NormStep::ALL
            .iter()
            .map(|s| (s.name(), "NormStep::ALL", "Norm::without")),
    );
    want.extend(
        CitationRule::ALL
            .iter()
            .map(|r| (r.name(), "CitationRule::ALL", "citations_without")),
    );
    want.extend(
        ViewRule::ALL
            .iter()
            .map(|r| (r.name(), "ViewRule::ALL", "text_view_without")),
    );
    let got: Vec<(&str, &str, &str)> = rows
        .iter()
        .map(|r| (code(&r[0]), code(&r[1]), code(&r[2])))
        .collect();
    assert_eq!(got, want);
    for row in &rows {
        let part = code(&row[0]);
        let case = case_named(code(&row[3]));
        let (with, without) = removed(part, &case);
        assert_ne!(
            with, without,
            "removing {part} changes nothing in {}",
            row[3]
        );
    }
}

#[test]
fn the_code_table_is_match_errors() {
    let rows = table(&contract(), "Code");
    let codes: Vec<&str> = rows.iter().map(|r| code(&r[0])).collect();
    let all: Vec<&str> = MatchError::ALL.iter().map(|e| e.code()).collect();
    assert_eq!(codes, all);
    for (row, error) in rows.iter().zip(MatchError::ALL) {
        assert_eq!(error.to_string(), error.code());
        let case = case_named(code(&row[2]));
        let names: Vec<&str> = case["input"]["steps"]
            .as_array()
            .expect("steps")
            .iter()
            .map(|s| s.as_str().expect("a step"))
            .collect();
        let problems = norm(&case["input"]["norm"])
            .check(&names)
            .expect_err(&row[2]);
        assert!(
            problems.iter().any(|p| p.error == error),
            "{} does not give {}",
            row[2],
            error.code()
        );
    }
}

#[test]
fn the_names_are_the_contracts() {
    let text = contract();
    assert!(text.contains(&format!("`TEXT_VIEW_VERSION` is `{TEXT_VIEW_VERSION}`")));
    assert_eq!(TEXT_VIEW_VERSION, "pneuma-text-view/0");
    assert_eq!(pneuma_match::CITATION_PREFIX, "record://sha256:");
    for n in Norm::ALL {
        assert!(text.contains(&format!("`{}`", n.param())), "{}", n.param());
    }
    let forms: Vec<&str> = pneuma_match::Form::ALL.iter().map(|f| f.name()).collect();
    assert_eq!(forms, ["text", "json"]);
}

#[test]
fn the_unicode_version_is_the_segmenters() {
    let (major, minor, update) = unicode_segmentation::UNICODE_VERSION;
    assert_eq!(
        (major, minor, update),
        (
            u64::from(UNICODE_VERSION.0),
            u64::from(UNICODE_VERSION.1),
            u64::from(UNICODE_VERSION.2)
        )
    );
    assert_eq!(UNICODE_VERSION, (17, 0, 0));
    assert!(contract().contains("`UNICODE_VERSION` is `(17, 0, 0)`"));
}
