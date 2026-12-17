//! `pneuma-flush-cost --root <folder> [--seed <n>] [--records <n>] [--flush
//! on|off]`: build the generated vault of contract section 7 under a new
//! folder on `SqliteLog` through the real write path, with a durability
//! seam that counts every full flush and write-out and makes and times it
//! with `sync_durable` or `write_out`, or stubs it out, and write each
//! capture batch's cost as one line of JSON to standard output (contract
//! section 9, E20-T01 and E09-T05).
//!
//! The seed is 193, the records 2,000 and the flush on unless given. It
//! exits 0 when every batch synced the write-ahead log once, 1 when one
//! did not, the output written still, and 2 on arguments it does not take
//! or a run that failed, with the reason on standard error.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use pneuma_store::SqliteLog;
use pneuma_synth::flush::{holds, measure};
use pneuma_synth::generate::{Plan, SEED};

const USAGE: &str =
    "usage: pneuma-flush-cost --root <folder> [--seed <n>] [--records <n>] [--flush on|off]";

struct Args {
    root: PathBuf,
    seed: u64,
    records: u64,
    flush: bool,
}

fn args() -> Option<Args> {
    let mut a = Args {
        root: PathBuf::new(),
        seed: SEED,
        records: 2_000,
        flush: true,
    };
    let mut rest = std::env::args_os().skip(1);
    let mut root = None;
    while let Some(flag) = rest.next() {
        let value = rest.next()?;
        match flag.to_str()? {
            "--root" => root = Some(PathBuf::from(value)),
            "--seed" => a.seed = decimal(value.to_str()?)?,
            "--records" => a.records = decimal(value.to_str()?)?,
            "--flush" => {
                a.flush = match value.to_str()? {
                    "on" => true,
                    "off" => false,
                    _ => return None,
                }
            }
            _ => return None,
        }
    }
    a.root = root?;
    Some(a)
}

/// A decimal with no sign and no leading zero.
fn decimal(s: &str) -> Option<u64> {
    let ok =
        s == "0" || (!s.starts_with('0') && !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
    ok.then(|| s.parse().ok()).flatten()
}

fn main() -> ExitCode {
    let Some(a) = args() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let plan = match Plan::new(a.seed, a.records) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("pneuma-flush-cost: {e}");
            return ExitCode::from(2);
        }
    };
    let out = match measure::<SqliteLog>(&plan, &a.root, a.flush) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("pneuma-flush-cost: {e}");
            return ExitCode::from(2);
        }
    };
    if let Err(e) = write(&out.to_string()) {
        eprintln!("pneuma-flush-cost: standard output: {}", e.kind());
        return ExitCode::from(2);
    }
    if holds(&out) {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// The output on standard output. This binary is not the MCP server, whose
/// channel standard output will carry (foundation 4.2): its output is its
/// result.
#[allow(
    clippy::disallowed_methods,
    reason = "a binary of its own, never the MCP server: its output is its result"
)]
fn write(json: &str) -> std::io::Result<()> {
    let mut out = std::io::stdout().lock();
    out.write_all(json.as_bytes())?;
    out.write_all(b"\n")?;
    out.flush()
}
