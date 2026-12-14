//! `docs/contracts/verify.md`'s tables against the crate (section 11.3).

#![allow(clippy::unwrap_used)]

use pneuma_verify::Finding;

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
