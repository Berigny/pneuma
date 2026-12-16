//! A probe MCP server for E22-T01: rmcp 3.12.1 over stdio with two tools.
//! `round_trip_code` returns the 194-bit code of
//! `spikes/vectors/round-trip.json` as a decimal string, and `refuse`
//! always refuses, as a tool result. Standard output carries the protocol
//! alone; every log event goes to standard error.

pub mod log;
pub mod server;
pub mod vector;

use tracing::Level;

/// How to run the probe.
pub const USAGE: &str = "usage: pneuma-mcp-probe [--log error|warn|info|debug|trace]";

/// What the command line asks for.
#[derive(Debug, PartialEq, Eq)]
pub enum Args {
    /// Serve over stdio, logging at this level and less verbose ones.
    Serve(Level),
    /// Print the usage on standard error.
    Help,
    /// A usage error, with why.
    Usage(String),
}

/// Read the command line, without the program's name. The level is `warn`
/// unless `--log` names another.
pub fn read<I, S>(argv: I) -> Args
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut level = Level::WARN;
    let mut it = argv.into_iter();
    while let Some(a) = it.next() {
        match a.as_ref() {
            "-h" | "--help" => return Args::Help,
            "--log" => {
                let Some(v) = it.next() else {
                    return Args::Usage("--log needs a level".into());
                };
                level = match v.as_ref() {
                    "error" => Level::ERROR,
                    "warn" => Level::WARN,
                    "info" => Level::INFO,
                    "debug" => Level::DEBUG,
                    "trace" => Level::TRACE,
                    other => return Args::Usage(format!("unknown level {other:?}")),
                };
            }
            other => return Args::Usage(format!("unknown argument {other:?}")),
        }
    }
    Args::Serve(level)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_level_is_warn_unless_named() {
        assert_eq!(read::<[&str; 0], &str>([]), Args::Serve(Level::WARN));
        assert_eq!(read(["--log", "trace"]), Args::Serve(Level::TRACE));
        assert_eq!(read(["--log", "error"]), Args::Serve(Level::ERROR));
        assert_eq!(read(["--help"]), Args::Help);
        assert!(matches!(read(["--log"]), Args::Usage(_)));
        assert!(matches!(read(["--log", "loud"]), Args::Usage(_)));
        assert!(matches!(read(["--vault", "x"]), Args::Usage(_)));
    }
}
