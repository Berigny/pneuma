//! The contract's tables against the crate: section 3.2's refusals against
//! `StateError::ALL`, section 4.2's items against `Counted::ALL`, section
//! 10's removal table through `State::without`, and section 12.2's codes
//! against `Mismatch::ALL` (T25).

// Reads the contract from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use common::{final_json, log, session};
use pneuma_state::{Counted, Mismatch, State, StateError};

/// The rows of the first table after a heading of
/// `docs/contracts/state.md`, each as its cells, the header and the rule
/// left out.
fn table(heading: &str) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(common::root().join("docs/contracts/state.md")).unwrap();
    let after = text
        .split_once(&format!("\n{heading}\n"))
        .unwrap_or_else(|| panic!("no heading {heading}"))
        .1;
    after
        .lines()
        .skip_while(|l| !l.starts_with('|'))
        .take_while(|l| l.starts_with('|'))
        .skip(2)
        .map(|l| {
            l.trim_matches('|')
                .split(" | ")
                .map(|c| c.trim().to_string())
                .collect()
        })
        .collect()
}

/// A cell's code span, without its backticks.
fn code(cell: &str) -> &str {
    cell.trim_matches('`')
}

#[test]
fn the_refusal_table_lists_the_codes_in_order() {
    let rows = table("### 3.2 Refusals");
    let codes: Vec<&str> = rows.iter().map(|r| code(&r[0])).collect();
    let ours: Vec<&str> = StateError::ALL.iter().map(|e| e.code()).collect();
    assert_eq!(codes, ours);
    for e in StateError::ALL {
        assert_eq!(e.to_string(), e.code());
    }
}

#[test]
fn the_items_table_lists_each_item_with_its_factor_in_order() {
    let rows = table("### 4.2 Items");
    assert_eq!(rows.len(), Counted::ALL.len());
    for (row, item) in rows.iter().zip(Counted::ALL) {
        assert_eq!(code(&row[0]), item.name());
        assert_eq!(row[1], item.factor().name(), "{}", item.name());
        assert_eq!(Counted::from_name(item.name()), Some(item));
    }
    assert_eq!(Counted::from_name("intact"), None);
    // The adaptation items, in order, are the standing batch's counts after
    // intact, linked and constraint (decide contract, section 5.1).
    let adaptation: Vec<&str> = Counted::ALL
        .iter()
        .filter(|c| c.factor() == pneuma_grade::Factor::Adaptation)
        .map(|c| c.name())
        .collect();
    let counts: Vec<&str> = pneuma_decide::COUNTS[3..].to_vec();
    assert_eq!(adaptation, counts);
    assert_eq!(Counted::ADAPTATION.map(Counted::name).to_vec(), counts);
}

#[test]
fn removing_each_item_changes_the_case_section_10_names() {
    let rows = table("## 10. Removal");
    assert_eq!(rows.len(), Counted::ALL.len());
    for (row, item) in rows.iter().zip(Counted::ALL) {
        let (factor, name) = code(&row[0]).split_once(": ").unwrap();
        assert_eq!((factor, name), (item.factor().name(), item.name()));
        let case = session(code(&row[1]));
        let mut kept = State::new(common::shipped());
        let mut without = State::without(common::shipped(), item);
        for i in log(&case) {
            kept.apply(&i).unwrap();
            without.apply(&i).unwrap();
        }
        assert_eq!(final_json(&kept), case["expect"]["final"], "{name}");
        assert_ne!(
            final_json(&without),
            case["expect"]["final"],
            "removing {name} changes nothing in {}",
            code(&row[1])
        );
        let counted = without
            .records()
            .iter()
            .any(|v| v.items.iter().any(|(c, _)| *c == item));
        assert!(!counted, "{name} is counted without it");
    }
}

#[test]
fn t25_the_written_events_table_lists_the_codes_in_order() {
    let rows = table("### 12.2 Written events");
    let codes: Vec<&str> = rows.iter().map(|r| code(&r[0])).collect();
    let ours: Vec<&str> = Mismatch::ALL.iter().map(|m| m.code()).collect();
    assert_eq!(codes, ours);
    assert_eq!(pneuma_state::NOTHING_DUE, "nothing-due");
}
