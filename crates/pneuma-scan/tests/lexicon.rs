//! The lexicon, read from design section 2 (`docs/contracts/scan.md`,
//! section 1). Synthetic tables use made-up words; the design's own table
//! is checked by shape and counts, so this file spells no internal term.

mod common;

use common::{design, read};
use pneuma_scan::{lexicon, section_two, ScanError, DESIGN};

fn texts(design_md: &str) -> Vec<String> {
    lexicon(design_md)
        .expect("a lexicon")
        .terms()
        .iter()
        .map(|t| t.text().to_owned())
        .collect()
}

#[test]
fn s1_ranges_expand() {
    let got = texts(&design(&[
        ("Zorb, Q3-Q6", "Alpha"),
        ("Glim stone W1-W2, \"quibs\"", "Beta"),
        ("(V8-V10)", "Gamma"),
    ]));
    let want = [
        "Glim stone",
        "Q3",
        "Q4",
        "Q5",
        "Q6",
        "V10",
        "V8",
        "V9",
        "W1",
        "W2",
        "Zorb",
        "quibs",
    ];
    assert_eq!(got, want);
}

#[test]
fn s1_hyphens_that_are_not_ranges_stay() {
    let got = texts(&design(&[(
        "x-ray tone; base-9 cue; Q6-Q3; Q3-Q3; Q1-R2; q1-q2",
        "Alpha",
    )]));
    assert_eq!(
        got,
        [
            "Q1-R2",
            "Q3-Q3",
            "Q6-Q3",
            "base-9 cue",
            "q1-q2",
            "x-ray tone"
        ]
    );
}

#[test]
fn s2_groups_parentheses_colons_and_heads() {
    let got = texts(&design(&[
        ("Torva (soft hum, Brim); Kelp (low hum)", "Alpha; Beta"),
        (
            "Rank 6 (zeal); 7 (tact, poise); 8 (calm)",
            "Gamma; Delta; Epsilon",
        ),
        ("Grove: Oak, Elm (T0-T1)", "Zeta"),
        ("42, 42 tally", "Eta"),
        ("Mox: wide, Mox × Lune", "Theta"),
    ]));
    let want = [
        "42",
        "42 tally",
        "Brim",
        "Elm",
        "Grove",
        "Kelp",
        "Mox",
        "Mox × Lune",
        "Oak",
        "Rank 6",
        "Rank 7",
        "Rank 8",
        "T0",
        "T1",
        "Torva",
        "calm",
        "low hum",
        "poise",
        "soft hum",
        "tact",
        "wide",
        "zeal",
    ];
    assert_eq!(got, want);
}

#[test]
fn s2_a_term_appears_once() {
    let got = texts(&design(&[("Zorb, Zorb", "Alpha"), ("Zorb", "Beta")]));
    assert_eq!(got, ["Zorb"]);
}

#[test]
fn s3_no_section_two_is_an_empty_lexicon() {
    let no_section =
        "# A design\n\n## 1. One\n\n| Internal term | Plain alias |\n|---|---|\n| Zorb | Alpha |\n";
    assert_eq!(lexicon(no_section), Err(ScanError::EmptyLexicon));
    assert_eq!(lexicon(""), Err(ScanError::EmptyLexicon));
}

#[test]
fn s3_no_table_or_no_rows_is_an_empty_lexicon() {
    let no_table = "## 2. Words we use\n\nNo table here.\n\n## 3. Next\n";
    assert_eq!(lexicon(no_table), Err(ScanError::EmptyLexicon));
    assert_eq!(lexicon(&design(&[])), Err(ScanError::EmptyLexicon));
    let other_header = "## 2. Words\n\n| Term | Alias |\n|---|---|\n| Zorb | Alpha |\n";
    assert_eq!(lexicon(other_header), Err(ScanError::EmptyLexicon));
    let blank_cells = design(&[(" ", "Alpha"), ("( , ; )", "Beta")]);
    assert_eq!(lexicon(&blank_cells), Err(ScanError::EmptyLexicon));
}

#[test]
fn s3_the_table_after_section_two_is_not_read() {
    let later = "## 2. Words\n\nNone.\n\n## 3. Next\n\n| Internal term | Plain alias |\n|---|---|\n| Zorb | Alpha |\n";
    assert_eq!(lexicon(later), Err(ScanError::EmptyLexicon));
}

#[test]
fn s3_only_a_header_of_both_cells_starts_the_table() {
    for header in ["| Internal term | Meaning |", "| Term | Plain alias |"] {
        let text = format!("## 2. Words\n\n{header}\n|---|---|\n| Zorb | Alpha |\n\n| Internal term | Plain alias |\n|---|---|\n| Quib | Beta |\n");
        assert_eq!(texts(&text), ["Quib"], "{header}");
    }
}

#[test]
fn s3_the_table_ends_at_its_last_row() {
    let text = "## 2. Words\n\n| Internal term | Plain alias |\n|---|---|\n| Zorb | Alpha |\n\n| Internal term | Plain alias |\n|---|---|\n| Quib | Beta |\n";
    assert_eq!(texts(text), ["Zorb"]);
}

#[test]
fn s2_a_term_that_is_its_own_alias_begins_none() {
    let lex = lexicon(&design(&[("Zorb", "zorb"), ("Quib", "quib stone")])).expect("a lexicon");
    let zorb = lex.term("Zorb").expect("a term");
    assert!(!zorb.begins_alias());
    let quib = lex.term("Quib").expect("a term");
    assert!(quib.begins_alias());
    assert_eq!(quib.alias_rests(), [vec!["stone".to_owned()]]);
}

#[test]
fn s4_a_row_without_two_cells_is_refused() {
    let text =
        "Intro\n\n## 2. Words\n\n| Internal term | Plain alias |\n|---|---|\n| Zorb | Alpha |\n|\n";
    assert_eq!(lexicon(text), Err(ScanError::DesignTable { line: 8 }));
    assert_eq!(ScanError::DesignTable { line: 8 }.code(), "design-table");
}

#[test]
fn s5_section_two_runs_from_its_heading_to_the_next() {
    let text = "# T\n\n## 2. Words\n\nbody\n\n## 3. Next\n";
    let range = section_two(text).expect("section 2");
    assert_eq!(&text[range], "## 2. Words\n\nbody\n\n");
    let last = "## 2. Words\n\nbody\n";
    assert_eq!(section_two(last), Some(0..last.len()));
    assert_eq!(section_two("## 20. Not it\n"), None);
    assert_eq!(section_two("# 2. Not it\n## 3. Nor this\n"), None);
}

#[test]
fn s5_the_designs_lexicon() {
    let design = read(DESIGN);
    let lex = lexicon(&design).expect("the design's lexicon");
    let terms: Vec<&str> = lex.terms().iter().map(|t| t.text()).collect();
    // Every term is trimmed, single-spaced and unique, in sorted order.
    let mut sorted = terms.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(terms, sorted);
    for t in &terms {
        assert!(
            !t.is_empty() && t.trim() == *t && !t.contains("  "),
            "{t:?}"
        );
        assert!(!t.contains(['(', ')', ';', ',', ':', '"', '|']), "{t:?}");
    }
    // Four ranges expand to 6 + 12 + 8 + 5 members: a capital and a number.
    let members = terms
        .iter()
        .filter(|t| {
            let (head, number) = t.split_at(1);
            head.bytes().all(|b| b.is_ascii_uppercase())
                && !number.is_empty()
                && number.bytes().all(|b| b.is_ascii_digit())
        })
        .count();
    assert_eq!(
        members,
        6 + 12 + 8 + 5 + 1,
        "the ranges, and one single code"
    );
    assert_eq!(terms.len(), 132);
    // Exactly two terms begin a plain alias of the table.
    let a = lex.terms().iter().filter(|t| t.begins_alias()).count();
    assert_eq!(a, 2);
}
