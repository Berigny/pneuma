//! CI's `macos` job runs these tests through the test report's prefix, so
//! a record can cite them in `test-report-macos`, and `deny` checks the
//! probe's graph (docs/contracts/ci.md, reading 56). Read as text: the
//! steps are found by their exact lines.

#![allow(clippy::unwrap_used)]

use std::path::Path;

const TESTS: &str = "python3 -I tools/test_report.py run cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked";
const DENY: &str = "cargo +1.89.0 deny --manifest-path spikes/keychain-probe/Cargo.toml --locked --config deny.toml check";

/// The lines of job `name` in `ci.yml`: from its key, two spaces in, to
/// the next job's.
fn job(ci: &str, name: &str) -> Vec<String> {
    let mut lines = ci.lines().skip_while(|l| *l != format!("  {name}:"));
    let first = lines.next().unwrap_or_default();
    assert!(!first.is_empty(), "no job {name}");
    lines
        .take_while(|l| !(l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':')))
        .map(str::to_string)
        .collect()
}

/// The step of `job` whose lines hold `line`: from its `- ` to the next.
fn step(job: &[String], line: &str) -> Vec<String> {
    let at: Vec<usize> = job
        .iter()
        .enumerate()
        .filter(|(_, l)| l.trim() == line || l.trim() == format!("run: {line}"))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(at.len(), 1, "{line}");
    let start = (0..=at[0])
        .rev()
        .find(|&i| job[i].trim_start().starts_with("- "))
        .unwrap();
    let end = (start + 1..job.len())
        .find(|&i| job[i].trim_start().starts_with("- "))
        .unwrap_or(job.len());
    job[start..end].to_vec()
}

fn ci() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(".github/workflows/ci.yml")).unwrap()
}

#[test]
fn ci_s_macos_job_runs_the_probe_s_tests() {
    let ci = ci();
    let macos = job(&ci, "macos");
    assert!(macos.iter().any(|l| l.trim() == "runs-on: macos-latest"));
    let step = step(&macos, TESTS);
    for key in ["if:", "continue-on-error:", "shell:"] {
        assert!(
            step.iter()
                .all(|l| !l.trim_start().trim_start_matches("- ").starts_with(key)),
            "{key} on the step"
        );
    }
}

#[test]
fn ci_s_deny_job_checks_the_probe_s_graph() {
    let ci = ci();
    let deny = job(&ci, "deny");
    let step = step(&deny, DENY);
    for key in ["if:", "continue-on-error:", "shell:"] {
        assert!(
            step.iter()
                .all(|l| !l.trim_start().trim_start_matches("- ").starts_with(key)),
            "{key} on the step"
        );
    }
}
