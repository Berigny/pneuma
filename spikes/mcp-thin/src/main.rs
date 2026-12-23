//! `pneuma-mcp-thin --vault DIR [--keys DIR] [--log LEVEL]`: the thin MCP
//! server over stdio (`docs/spikes/mcp-thin.md`). Exit 0 when the client
//! closes the channel, 1 when the vault is refused or the channel fails,
//! 2 on a usage error. Standard output carries only the protocol.
//!
//! `pneuma-mcp-thin hook --vault DIR`: one Claude Code hook call, written
//! into the spool beside the vault. Exit 0 when written, 1 otherwise, never
//! 2, and nothing on standard output.
//!
//! `pneuma-mcp-thin share` and `pneuma-mcp-thin sync` share the vault's
//! entries with other devices through a git repository
//! ([`pneuma_mcp_thin::share`]).

use std::process::ExitCode;

use pneuma_mcp_thin::args::{read, Read, USAGE};
use pneuma_mcp_thin::held::IN_USE;
use pneuma_mcp_thin::server::{start, Server};
use pneuma_mcp_thin::share::COMMANDS;
use rmcp::ServiceExt;

fn main() -> ExitCode {
    let argv: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    if let Some((first, rest)) = argv.split_first() {
        if first == "hook" {
            return pneuma_mcp_thin::hook::main(rest);
        }
        if let Some(command) = first.to_str().filter(|c| COMMANDS.contains(c)) {
            return pneuma_mcp_thin::share::main(command, rest);
        }
    }
    let args = match read(argv) {
        Read::Run(a) => a,
        Read::Help => {
            eprintln!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Read::Usage(why) => {
            eprintln!("pneuma-mcp-thin: {why}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    pneuma_mcp_thin::log::install(args.level);
    let (jobs, worker) = match start(args.paths, args.client, args.shared) {
        Ok(started) => started,
        Err(r) => {
            eprintln!("pneuma-mcp-thin: refused: {}: {}", r.code, r.detail);
            if r.is_locked() {
                eprintln!("{IN_USE}");
            }
            return ExitCode::from(1);
        }
    };
    tracing::info!("serving over stdio");
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("pneuma-mcp-thin: runtime: {}", e.kind());
            return ExitCode::from(1);
        }
    };
    let served = runtime.block_on(async move {
        let service = Server::new(jobs, args.client)
            .serve(rmcp::transport::stdio())
            .await
            .map_err(|e| e.to_string())?;
        service.waiting().await.map_err(|e| e.to_string())
    });
    // Dropping the runtime drops every task it still holds, and with them
    // the last senders of jobs, so the vault's thread ends and the vault
    // closes, releasing the log's lease, before the process does.
    drop(runtime);
    let _ = worker.join();
    match served {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pneuma-mcp-thin: {e}");
            ExitCode::from(1)
        }
    }
}
