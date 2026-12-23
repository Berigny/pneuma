//! The figures the README and the findings quote are the ones the code
//! gives: `figures.txt` is a fresh report, and every figure line quoted in
//! either document is a line of it.

use std::path::{Path, PathBuf};

use pneuma_term_fingerprint::figures::{report, BITS, FORMAT, GROUPS, HUNDREDTHS};

fn spike() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn held() -> String {
    std::fs::read_to_string(spike().join("figures.txt")).expect("figures.txt")
}

/// The first word of each kind of figure line.
const KINDS: [&str; 5] = ["eval", "set-n", "size ", "tree-rule ", "language "];

#[test]
fn figures_txt_is_a_fresh_report() {
    let fresh = report();
    assert_eq!(
        fresh,
        held(),
        "figures.txt differs from a fresh run: \
         cargo run --locked --manifest-path spikes/term-fingerprint/Cargo.toml > spikes/term-fingerprint/figures.txt"
    );
    assert!(fresh.is_ascii());
    assert_eq!(fresh.lines().next(), Some(FORMAT));
    assert!(fresh
        .lines()
        .skip(1)
        .all(|l| KINDS.iter().any(|k| l.starts_with(k))));
}

#[test]
fn the_report_has_every_task_at_every_setting() {
    let held = held();
    let count = |start: &str| held.lines().filter(|l| l.starts_with(start)).count();
    // Eight tasks on the eval's records and two for each group of the
    // seeded set: eight settings of each method and two closing lines.
    let per_task = BITS.len() + HUNDREDTHS.len() + 2;
    assert_eq!(per_task, 18);
    assert_eq!(count("eval-"), 8 * per_task);
    assert_eq!(count("set-n"), GROUPS.len() * (2 * per_task + 1));
    assert_eq!(count("eval seed=47 "), 1);
    assert_eq!(count("eval different texts="), 1);
    assert_eq!(count("size "), 2);
    assert_eq!(count("tree-rule "), 2);
    assert_eq!(count("language "), 16);
    assert_eq!(
        held.lines().count(),
        1 + 2 + 8 * per_task + 7 * 37 + 2 + 2 + 16
    );
}

/// What a whole copy must give, whatever the records: every query finds
/// its copy at no differing bits and at 100 hundredths.
#[test]
fn a_whole_paste_is_always_found() {
    let held = held();
    for line in [
        "eval-paste-whole fingerprint bits<=0 found=552/552 ",
        "eval-paste-whole test-model hundredths>=100 found=552/552 ",
    ] {
        assert!(held.lines().any(|l| l.starts_with(line)), "{line}");
    }
}

/// The figure lines a document quotes: those inside its fenced blocks,
/// indented under a list item or not.
fn quoted(path: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut fenced = false;
    let mut lines = Vec::new();
    for line in text.lines().map(str::trim_start) {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if fenced && KINDS.iter().any(|k| line.starts_with(k)) {
            lines.push(line.to_owned());
        }
    }
    lines
}

#[test]
fn every_figure_a_document_quotes_is_a_line_of_the_report() {
    let held = held();
    let lines: Vec<&str> = held.lines().collect();
    let root = spike().join("../..");
    for (doc, at_least) in [
        (spike().join("README.md"), 10),
        (
            root.join(
                "development/epics/epic-57-borrowed-patterns/findings/02-term-fingerprint.md",
            ),
            40,
        ),
    ] {
        let quoted = quoted(&doc);
        assert!(
            quoted.len() >= at_least,
            "{} quotes {} figure lines",
            doc.display(),
            quoted.len()
        );
        for line in quoted {
            assert!(
                lines.contains(&line.as_str()),
                "{} quotes a line the report does not give: {line}",
                doc.display()
            );
        }
    }
}
