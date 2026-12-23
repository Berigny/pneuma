//! The spike's figures, from the command line.
//!
//! ```text
//! term-fingerprint-figures [--times]
//! ```
//!
//! With no argument it writes the report `figures.txt` holds. `--times`
//! writes the times of this machine instead, which no file holds. Exit
//! status 0, or 2 on a wrong argument and 1 when the output cannot be
//! written.

use std::io::Write as _;
use std::process::ExitCode;

use pneuma_term_fingerprint::figures::{report, timings};

const USAGE: &str = "usage: term-fingerprint-figures [--times]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let text = match args.as_slice() {
        [] => report(),
        [flag] if flag == "--times" => timings(),
        _ => {
            eprintln!("term-fingerprint-figures: unknown arguments\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match write_stdout(&text) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("term-fingerprint-figures: the output was not written: {e}");
            ExitCode::from(1)
        }
    }
}

/// The output on standard output. This binary is not the MCP server, whose
/// channel standard output will carry (foundation 4.2): its output is its
/// result.
#[allow(
    clippy::disallowed_methods,
    reason = "a binary of its own, never the MCP server: its output is its result"
)]
fn write_stdout(text: &str) -> std::io::Result<()> {
    let mut out = std::io::stdout().lock();
    out.write_all(text.as_bytes())?;
    out.flush()
}
