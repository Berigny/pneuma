//! `pneuma-synth-vault --root <folder> [--seed <n>] [--records <n>] [--log
//! sqlite|mem]`: build the generated vault of contract section 7 under a
//! new folder through the real write path, read its shape, answer the
//! fixed query set, and write the output as one line of JSON to standard
//! output.
//!
//! The seed is 193 and the records 50,000 unless given, foundation 5.11's
//! vault; each push builds the 2,000-record one twice, in two processes,
//! and compares the outputs byte for byte (`tests/generated.rs`). The
//! output names no folder, so two runs under two folders give the same
//! bytes. It exits 0 when the vault's shape equals the plan's and a plan of
//! 50,000 records or more keeps the stated shape; 1 when one does not
//! hold, the output written still; and 2 on arguments
//! it does not take or a run that failed, with the reason on standard
//! error.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use evidence_store::{MemLog, SqliteLog};
use pneuma_synth::generate::{build, holds, Plan, RECORDS, SEED};

const USAGE: &str =
    "usage: pneuma-synth-vault --root <folder> [--seed <n>] [--records <n>] [--log sqlite|mem] [--syncs on|off]";

struct Args {
    root: PathBuf,
    seed: u64,
    records: u64,
    sqlite: bool,
    sync: bool,
}

fn args() -> Option<Args> {
    let mut a = Args {
        root: PathBuf::new(),
        seed: SEED,
        records: RECORDS,
        sqlite: true,
        sync: true,
    };
    let mut rest = std::env::args_os().skip(1);
    let mut root = None;
    while let Some(flag) = rest.next() {
        let value = rest.next()?;
        match flag.to_str()? {
            "--root" => root = Some(PathBuf::from(value)),
            "--seed" => a.seed = decimal(value.to_str()?)?,
            "--records" => a.records = decimal(value.to_str()?)?,
            "--log" => {
                a.sqlite = match value.to_str()? {
                    "sqlite" => true,
                    "mem" => false,
                    _ => return None,
                }
            }
            "--syncs" => {
                a.sync = match value.to_str()? {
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
            eprintln!("pneuma-synth-vault: {e}");
            return ExitCode::from(2);
        }
    };
    let built = if a.sqlite {
        build::<SqliteLog>(&plan, &a.root, a.sync)
    } else {
        build::<MemLog>(&plan, &a.root, a.sync)
    };
    let out = match built {
        Ok(v) => v,
        Err(e) => {
            eprintln!("pneuma-synth-vault: {e}");
            return ExitCode::from(2);
        }
    };
    if let Err(e) = write(&out.to_string()) {
        eprintln!("pneuma-synth-vault: standard output: {}", e.kind());
        return ExitCode::from(2);
    }
    if holds(&plan, &out) {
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
