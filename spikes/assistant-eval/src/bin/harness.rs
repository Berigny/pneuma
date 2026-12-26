//! The harness, from the command line: one synthetic person, generated
//! from its parameters, run against the vault and three baselines.
//!
//! ```text
//! assistant-eval-harness [--axes-probes] [--seed N] [--periods N] [--turns N] [--noise PCT]
//!                        [--taint PCT] [--probe-every N] [--top-k N]
//!                        [--window TOKENS] [--trace] [--projection] [--out PATH | --golden]
//! ```
//!
//! The vault lives in a throwaway folder under the system's temporary
//! folder, gone when the run ends. `--out` writes the lines to PATH, or to
//! standard output when PATH is `-` (the default); `--golden` writes only
//! the run's parameters, byte count and sha256. `--trace` adds a `trace`
//! line for each probe. `--projection` adds a delta of visible checked
//! replies before each use. Exit status 0, or 2 on a
//! wrong argument and 1 when the run stops or its output cannot be written.

use std::io::Write as _;
use std::process::ExitCode;

use pneuma_assistant_eval::harness::{run_with_projection, Prototype, Settings, SETTING_BOUNDS};
use pneuma_assistant_eval::{generate, generate_axes, sha256_hex, Params, BOUNDS};

const USAGE: &str = "usage: assistant-eval-harness [--axes-probes] [--seed N] [--periods N] [--turns N] [--noise PCT] [--taint PCT] [--probe-every N] [--top-k N] [--window TOKENS] [--trace] [--prototype NAME|matrix|stated-facts|paired-sources] [--word-order] [--projection] [--out PATH | --golden]";

enum Out {
    Path(String),
    Golden,
}

fn parse(args: &[String]) -> Result<(Params, Settings, Out, Vec<Prototype>), String> {
    let mut params = Params::default();
    let mut settings = Settings::default();
    let mut out = Out::Path("-".to_owned());
    let mut trials = Vec::new();
    let mut args = args.iter();
    while let Some(flag) = args.next() {
        if flag == "--word-order" {
            if !trials.contains(&Prototype::Order) {
                trials.push(Prototype::Order);
            }
            continue;
        }
        if flag == "--golden" {
            out = Out::Golden;
            continue;
        }
        if flag == "--trace" {
            settings.trace = true;
            continue;
        }
        let given = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
        if flag == "--prototype" {
            if given == "matrix" {
                for arm in Prototype::ALL {
                    if !trials.contains(&arm) {
                        trials.push(arm);
                    }
                }
            } else if given == "stated-facts" {
                for arm in Prototype::STATED {
                    if !trials.contains(&arm) {
                        trials.push(arm);
                    }
                }
            } else if given == "paired-sources" {
                // E59-T10's readers beside the widest of E59-T09's, at the
                // same log cuts.
                for arm in [Prototype::StatedReplace]
                    .into_iter()
                    .chain(Prototype::PAIRED)
                {
                    if !trials.contains(&arm) {
                        trials.push(arm);
                    }
                }
            } else {
                let trial = Prototype::ALL
                    .iter()
                    .chain(Prototype::STATED.iter())
                    .chain(Prototype::PAIRED.iter())
                    .find(|p| p.name() == given)
                    .ok_or_else(|| format!("unknown prototype {given}"))?;
                if !trials.contains(trial) {
                    trials.push(*trial);
                }
            }
            continue;
        }
        if flag == "--out" {
            out = Out::Path(given.clone());
            continue;
        }
        let key = flag.strip_prefix("--").map(|k| k.replace('-', "_"));
        let decimal = !given.is_empty()
            && given.bytes().all(|b| b.is_ascii_digit())
            && (given.len() == 1 || !given.starts_with('0'));
        let value = given
            .parse::<u64>()
            .ok()
            .filter(|_| decimal)
            .ok_or_else(|| format!("{flag} takes a decimal integer, not {given}"))?;
        if let Some((name, _, _)) = BOUNDS.iter().find(|(n, _, _)| Some(*n) == key.as_deref()) {
            params.set(name, value);
            continue;
        }
        let Some((name, lo, hi)) = SETTING_BOUNDS
            .iter()
            .find(|(n, _, _)| Some(*n) == key.as_deref())
        else {
            return Err(format!("unknown argument {flag}"));
        };
        if value < *lo || value > *hi {
            return Err(format!("{name} is {value}, outside {lo} to {hi}"));
        }
        match *name {
            "top_k" => settings.top_k = u8::try_from(value).unwrap_or(u8::MAX),
            _ => settings.window = value,
        }
    }
    params.check()?;
    Ok((params, settings, out, trials))
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let axes = args.iter().any(|s| s == "--axes-probes");
    let project = args.iter().any(|s| s == "--projection");
    args.retain(|s| s != "--axes-probes" && s != "--projection");
    let generate = if axes { generate_axes } else { generate };
    let (params, settings, out, trials) = match parse(&args) {
        Ok(parsed) => parsed,
        Err(why) => {
            eprintln!("assistant-eval-harness: {why}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let result = tempfile::tempdir()
        .map_err(|e| e.to_string())
        .and_then(|dir| {
            run_with_projection(
                &generate(&params),
                &params,
                &settings,
                dir.path(),
                &trials,
                project,
            )
            .map_err(|e| e.to_string())
        });
    let r = match result {
        Ok(r) => r,
        Err(why) => {
            eprintln!("assistant-eval-harness: the run stopped: {why}");
            return ExitCode::from(1);
        }
    };
    let written = match out {
        Out::Golden => write_stdout(&format!(
            "{} top_k={} window={}{}{} bytes={} sha256={}\n",
            params.golden_key(),
            settings.top_k,
            settings.window,
            if settings.trace { " trace=1" } else { "" },
            if project { " projection=1" } else { "" },
            r.text.len(),
            sha256_hex(r.text.as_bytes())
        )),
        Out::Path(path) if path == "-" => write_stdout(&r.text),
        Out::Path(path) => std::fs::write(&path, r.text.as_bytes()),
    };
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("assistant-eval-harness: the output was not written: {e}");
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
