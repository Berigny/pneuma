//! `docs/contracts/verify.md`'s tables against the crate (section 11.3).

#![allow(clippy::unwrap_used)]

mod common;

use pneuma_profile::{Content, Data, FactLog, Kind, Record, RecordId, Seq};
use pneuma_state::{verify_written, Mismatch, State};
use pneuma_store::MemLog;
use pneuma_verify::{codes_as_of, verify_vault, Finding, Found, Report};

const CONTRACT: &str = include_str!("../../../docs/contracts/verify.md");

/// The first cell of each row of the table under `heading`.
fn first_cells(heading: &str) -> Vec<String> {
    let start = CONTRACT.find(heading).unwrap();
    CONTRACT[start..]
        .lines()
        .skip_while(|l| !l.starts_with('|'))
        .take_while(|l| l.starts_with('|'))
        .skip(2)
        .map(|l| {
            l.split('|')
                .nth(1)
                .unwrap()
                .trim()
                .trim_matches('`')
                .to_string()
        })
        .collect()
}

#[test]
fn the_findings_table_lists_finding_all_in_order() {
    let codes: Vec<&str> = Finding::ALL.iter().map(|f| f.code()).collect();
    assert_eq!(first_cells("### 1.1 The eight"), codes);
    for f in Finding::ALL {
        assert_eq!(f.to_string(), f.code());
    }
}

#[test]
fn the_conformance_line_lists_finding_all_in_order() {
    let line = CONTRACT
        .lines()
        .find(|l| l.starts_with("- **Error codes.** `Finding::ALL`, in this order: "))
        .unwrap();
    let listed: Vec<&str> = line
        .split(": ")
        .nth(1)
        .unwrap()
        .split(". ")
        .next()
        .unwrap()
        .split(", ")
        .map(|c| c.trim_matches('`'))
        .collect();
    let codes: Vec<&str> = Finding::ALL.iter().map(|f| f.code()).collect();
    assert_eq!(listed, codes);
}

#[test]
fn the_blob_table_names_findings_of_finding_all() {
    let start = CONTRACT.find("| `BlobDetail` | Finding |").unwrap();
    let findings: Vec<String> = CONTRACT[start..]
        .lines()
        .take_while(|l| l.starts_with('|'))
        .skip(2)
        .map(|l| l.split('|').nth(2).unwrap().trim().to_string())
        .collect();
    assert_eq!(findings.len(), 5);
    for f in findings.iter().skip(1) {
        assert!(
            Finding::ALL.iter().any(|x| format!("`{}`", x.code()) == *f),
            "{f}"
        );
    }
}

#[test]
fn a_finding_reads_as_its_code_seq_record_and_factor() {
    use pneuma_profile::Seq;
    use pneuma_verify::Found;
    let found = |seq: Option<u64>, record: Option<&str>| Found {
        finding: Finding::GradeMismatch,
        seq: seq.map(Seq),
        record: record.map(str::to_string),
        factor: "inline.counts.linked".into(),
    };
    assert_eq!(
        found(Some(7), Some("sha256:ab")).to_string(),
        "grade-mismatch at seq 7, sha256:ab: inline.counts.linked"
    );
    assert_eq!(
        found(None, None).to_string(),
        "grade-mismatch: inline.counts.linked"
    );
}

/// Reference for the original two-fold verifier over a synthetic session
/// whose items all pass the store, profile and log rules.
fn separate_fold_report(session: &common::Session<MemLog>, at: Seq) -> Report {
    let facts = session.vault.facts();
    let shipped = pneuma_decide::shipped().unwrap();
    let state = State::as_of(facts, at, shipped).unwrap();
    let mut findings = Vec::new();
    let mut deferred = Vec::new();
    for finding in verify_written(facts, at, shipped).unwrap() {
        if finding.finding == Mismatch::Grade {
            findings.push(Found {
                finding: Finding::GradeMismatch,
                seq: Some(finding.seq),
                record: Some(finding.subject),
                factor: finding.field,
            });
        } else {
            deferred.push(finding);
        }
    }
    findings.sort();
    findings.dedup();
    let items = facts.upto(at);
    Report {
        as_of: at,
        findings,
        erased: Vec::new(),
        unsigned_tail: at.0,
        records: items.len() as u64,
        events: items
            .iter()
            .filter(|item| item.record.kind == Kind::Grade)
            .count() as u64,
        codes: codes_as_of(facts, at)
            .unwrap()
            .values()
            .map(|codes| codes.len() as u64)
            .sum(),
        grades: state
            .records()
            .iter()
            .map(|view| {
                (
                    RecordId::parse(&view.record).unwrap(),
                    view.graded.grade.name().to_string(),
                )
            })
            .collect(),
        deferred,
    }
}

fn change_grade_counts(record: &mut Record) {
    let Content::Inline(Data::Map(fields)) = &mut record.content else {
        panic!("grade has inline fields");
    };
    let Some(Data::Map(counts)) = fields.get_mut("counts") else {
        panic!("grade has counts");
    };
    let linked = counts["linked"].as_text().unwrap().parse::<u64>().unwrap();
    counts.insert("linked".into(), Data::decimal(linked + 1));
}

#[test]
fn canonical_reports_match_the_separate_folds_at_every_cut() {
    let clean = common::Session::<MemLog>::new();
    let edited = common::Session::<MemLog>::forged(&change_grade_counts);
    assert!(verify_vault(&clean.vault, clean.head()).unwrap().passed());
    assert!(!verify_vault(&edited.vault, edited.head()).unwrap().passed());
    for session in [clean, edited] {
        for seq in 1..=session.head().0 {
            let at = Seq(seq);
            let expected = separate_fold_report(&session, at);
            let actual = verify_vault(&session.vault, at).unwrap();
            assert_eq!(actual.to_json(), expected.to_json(), "seq {seq}");
        }
    }
}
