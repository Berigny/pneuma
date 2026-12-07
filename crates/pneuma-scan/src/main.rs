//! `pneuma-scan`: the repository's CI checks, as CI runs them
//! (`docs/contracts/scan.md`, section 8).
//!
//! ```text
//! pneuma-scan [--root DIR] leak      internal terms and model names in the files
//! pneuma-scan [--root DIR] commits   the same in commit messages on standard input
//! pneuma-scan [--root DIR] primes    data files that map words to lattice primes
//! pneuma-scan [--root DIR] deps      the dependency rules, over cargo metadata
//! pneuma-scan [--root DIR] purity    pure crates' sources, roots and normal trees
//! pneuma-scan [--root DIR] deletes   file removals outside the modules that own them
//! pneuma-scan [--root DIR] rules     the shipped rule sets: the engine's checker and their hashes
//! ```
//!
//! Findings go to standard error, one per line as `path:line: what`; the
//! exit status is 0 with none, 1 with some, and 2 when the run cannot be
//! made. `deps` and `purity` run Cargo in `DIR` with `--locked`.

#![deny(clippy::float_arithmetic)]

use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

use pneuma_scan::{run_checks, CargoCommand, Check, Input};

const USAGE: &str =
    "usage: pneuma-scan [--root DIR] leak | commits | primes | deps | purity | deletes | rules";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut root = PathBuf::from(".");
    let mut command = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--root" => match args.next() {
                Some(dir) => root = PathBuf::from(dir),
                None => return usage(),
            },
            "leak" | "commits" | "primes" | "deps" | "purity" | "deletes" | "rules"
                if command.is_none() =>
            {
                command = Some(arg)
            }
            _ => return usage(),
        }
    }
    let Some(name) = command else {
        return usage();
    };
    let checks = match name.as_str() {
        "leak" => vec![Check::Leak, Check::Names],
        "commits" => vec![Check::Commits],
        "primes" => vec![Check::Primes],
        "deps" => vec![Check::Deps],
        "purity" => vec![Check::Purity],
        "deletes" => vec![Check::Deletes],
        _ => vec![Check::Rules],
    };
    let mut messages = None;
    if name == "commits" {
        let mut input = String::new();
        if std::io::stdin().read_to_string(&mut input).is_err() {
            eprintln!("pneuma-scan commits: standard input is not UTF-8 text");
            return ExitCode::from(2);
        }
        messages = Some(input);
    }
    let cargo = CargoCommand::new(&root, &["--locked"]);
    let input = Input {
        root: &root,
        messages: messages.as_deref(),
        cargo: Some(&cargo),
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
