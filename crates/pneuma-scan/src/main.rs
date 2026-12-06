//! `pneuma-scan`: the repository's CI checks, as CI runs them
//! (`docs/contracts/scan.md`, section 8).
//!
//! ```text
//! pneuma-scan [--root DIR] leak      internal terms and model names in the files
//! pneuma-scan [--root DIR] commits   the same in commit messages on standard input
//! ```
//!
//! Findings go to standard error, one per line as `path:line: what`; the
//! exit status is 0 with none, 1 with some, and 2 when the run cannot be
//! made.

use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

use pneuma_scan::{run_checks, Check, Input};

const USAGE: &str = "usage: pneuma-scan [--root DIR] leak | commits";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut root = PathBuf::from(".");
    let mut command = None;
    while let Some(arg) = args.next() {
        match (arg.as_str(), args.len()) {
            ("--root", _) => match args.next() {
                Some(dir) => root = PathBuf::from(dir),
                None => return usage(),
            },
            ("leak" | "commits", _) if command.is_none() => command = Some(arg),
            _ => return usage(),
        }
    }
    let (checks, messages) = match command.as_deref() {
        Some("leak") => (vec![Check::Leak, Check::Names], None),
        Some("commits") => {
            let mut input = String::new();
            if std::io::stdin().read_to_string(&mut input).is_err() {
                eprintln!("pneuma-scan commits: standard input is not UTF-8 text");
                return ExitCode::from(2);
            }
            (vec![Check::Commits], Some(input))
        }
        _ => return usage(),
    };
    let name = command.unwrap_or_default();
    let input = Input {
        root: &root,
        messages: messages.as_deref(),
    };
    match run_checks(&checks, input) {
        Ok(findings) if findings.is_empty() => {
            eprintln!("pneuma-scan {name}: no findings");
            ExitCode::SUCCESS
        }
        Ok(findings) => {
            for f in &findings {
                eprintln!("{f}");
            }
            eprintln!("pneuma-scan {name}: {} findings", findings.len());
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("pneuma-scan {name}: {e}");
            ExitCode::from(2)
        }
    }
}

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}
