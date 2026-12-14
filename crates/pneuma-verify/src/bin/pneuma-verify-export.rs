//! `pneuma-verify-export <export folder>`: check an export in a process of
//! its own, with no keys, no vault and nothing read from the environment
//! (contract section 10; foundation 8.2, MVP (c)).
//!
//! It writes the report as one line of canonical JSON to standard output
//! and exits 0 when the export passed, 1 when it did not, and 2 when it
//! was not given one folder or could not read an export there, with the
//! reason on standard error.

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    // `args_os`, not `args`: a folder whose name is not UTF-8 is still a
    // folder, and `args` would panic on it.
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let [dir] = args.as_slice() else {
        eprintln!("usage: pneuma-verify-export <export folder>");
        return ExitCode::from(2);
    };
    match pneuma_verify::verify_export(Path::new(dir)) {
        Ok(report) => {
            if let Err(e) = write_report(&report.to_json()) {
                eprintln!("pneuma-verify-export: standard output: {}", e.kind());
                return ExitCode::from(2);
            }
            if report.passed() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(e) => {
            eprintln!("pneuma-verify-export: {e}");
            ExitCode::from(2)
        }
    }
}

/// The report on standard output. This binary is not the MCP server, whose
/// channel standard output will carry (foundation 4.2): its report is its
/// output.
#[allow(
    clippy::disallowed_methods,
    reason = "a binary of its own, never the MCP server: its report is its output"
)]
fn write_report(json: &str) -> std::io::Result<()> {
    let mut out = std::io::stdout().lock();
    out.write_all(json.as_bytes())?;
    out.write_all(b"\n")?;
    out.flush()
}
