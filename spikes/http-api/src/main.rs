//! `pneuma-http-api --vault DIR [--port N] [--token-file FILE]` and the thin
//! server's `--keys`, `--client`, `--shared` and `--log`.

use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io::{self, Write as _};
use std::path::PathBuf;
use std::process::ExitCode;

use pneuma_http_api::serve::{bind, Vaulted};
use pneuma_mcp_thin::args::{read, Read};
use pneuma_mcp_thin::held::fresh_key;

const USAGE: &str = "usage: pneuma-http-api --vault DIR [--keys DIR] [--client desktop|claude-code|codex-cli] [--shared] [--port N] [--token-file FILE] [--log error|warn|info|debug|trace]";
const PORT: u16 = 8787;

/// Write the secret where its owner alone can read it.
fn keep(path: &PathBuf, token: &str) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let file = options.open(path)?;
    // A file that was already there keeps its old mode unless it is set.
    #[cfg(unix)]
    file.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    writeln!(&file, "{token}")
}

fn usage(why: &str) -> ExitCode {
    eprintln!("pneuma-http-api: {why}\n{USAGE}");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let mut port = PORT;
    let mut token_file = None;
    let mut rest: Vec<OsString> = Vec::new();
    let mut argv = std::env::args_os().skip(1);
    while let Some(arg) = argv.next() {
        if arg == "--port" {
            match argv.next().and_then(|v| v.to_str()?.parse().ok()) {
                Some(n) => port = n,
                None => return usage("--port takes a number from 0 to 65535"),
            }
        } else if arg == "--token-file" {
            match argv.next() {
                Some(v) => token_file = Some(PathBuf::from(v)),
                None => return usage("--token-file needs a value"),
            }
        } else {
            rest.push(arg);
        }
    }
    let args = match read(rest) {
        Read::Run(a) => a,
        Read::Help => {
            eprintln!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Read::Usage(why) => return usage(&why),
    };
    pneuma_mcp_thin::log::install(args.level);
    let vault = match Vaulted::open(args.paths, args.client, args.shared) {
        Ok(v) => v,
        Err(r) => {
            eprintln!("pneuma-http-api: refused: {}: {}", r.code, r.detail);
            return ExitCode::from(1);
        }
    };
    let run = || -> Result<(), String> {
        let token = fresh_key().map_err(|r| r.code)?;
        let listener = bind(port).map_err(|e| e.to_string())?;
        let at = listener.local_addr().map_err(|e| e.to_string())?;
        match &token_file {
            Some(path) => keep(path, &token).map_err(|e| e.to_string())?,
            None => eprintln!("secret: {token}"),
        }
        eprintln!("listening on http://{at}");
        vault.serve(listener, token).map_err(|e| e.to_string())
    };
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("pneuma-http-api: {why}");
            ExitCode::from(1)
        }
    }
}
