//! The synthetic person's generator, from the command line.
//!
//! ```text
//! assistant-eval-person [--axes-probes] [--seed N] [--periods N] [--turns N] [--noise PCT]
//!                       [--taint PCT] [--probe-every N] [--out PATH | --golden]
//! ```
//!
//! `--out` writes the lines to PATH, or to standard output when PATH is `-`
//! (the default). `--golden` writes only the run's line for golden.txt: its
//! parameters, byte count and sha256. Exit status 0, or 2 on a wrong
//! argument and 1 when the output cannot be written.

use std::io::Write as _;
use std::process::ExitCode;

use pneuma_assistant_eval::{generate, generate_axes, golden_line, Params, BOUNDS};

const USAGE: &str = "usage: assistant-eval-person [--axes-probes] [--seed N] [--periods N] [--turns N] [--noise PCT] [--taint PCT] [--probe-every N] [--out PATH | --golden]";

enum Out {
    Path(String),
    Golden,
}

fn parse(args: &[String]) -> Result<(Params, Out), String> {
    let mut params = Params::default();
    let mut out = Out::Path("-".to_owned());
    let mut args = args.iter();
    while let Some(flag) = args.next() {
        if flag == "--golden" {
            out = Out::Golden;
            continue;
        }
        let given = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
        if flag == "--out" {
            out = Out::Path(given.clone());
            continue;
        }
        let key = flag.strip_prefix("--").map(|k| k.replace('-', "_"));
        let Some((name, _, _)) = BOUNDS.iter().find(|(n, _, _)| Some(*n) == key.as_deref()) else {
            return Err(format!("unknown argument {flag}"));
        };
        let decimal = !given.is_empty()
            && given.bytes().all(|b| b.is_ascii_digit())
            && (given.len() == 1 || !given.starts_with('0'));
        let value = given
            .parse::<u64>()
            .ok()
            .filter(|_| decimal)
            .ok_or_else(|| format!("{flag} takes a decimal integer, not {given}"))?;
        params.set(name, value);
    }
    params.check()?;
    Ok((params, out))
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let axes = args.iter().any(|s| s == "--axes-probes");
    args.retain(|s| s != "--axes-probes");
    let generate = if axes { generate_axes } else { generate };
    let (params, out) = match parse(&args) {
        Ok(parsed) => parsed,
        Err(why) => {
            eprintln!("assistant-eval-person: {why}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let person = generate(&params);
    let written = match out {
        Out::Golden => write_stdout(&(golden_line(&params, &person.text) + "\n")),
        Out::Path(path) if path == "-" => write_stdout(&person.text),
        Out::Path(path) => std::fs::write(&path, person.text.as_bytes()),
    };
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("assistant-eval-person: the output was not written: {e}");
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
