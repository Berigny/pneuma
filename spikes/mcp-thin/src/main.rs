//! `pneuma-mcp-thin --vault DIR [--keys DIR] [--log LEVEL]`: the thin MCP
//! server over stdio (`docs/spikes/mcp-thin.md`). Exit 0 when the client
//! closes the channel, 1 when the vault is refused or the channel fails,
//! 2 on a usage error. Standard output carries only the protocol.

use std::process::ExitCode;

use pneuma_mcp_thin::args::{read, Read, USAGE};
use pneuma_mcp_thin::server::{start, Server};
use rmcp::ServiceExt;

fn main() -> ExitCode {
    let args = match read(std::env::args_os().skip(1)) {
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
    let (jobs, worker) = match start(args.paths) {
        Ok(started) => started,
        Err(r) => {
            eprintln!("pneuma-mcp-thin: refused: {}: {}", r.code, r.detail);
            return ExitCode::from(1);
        }
    };
    tracing::info!("vault open; serving over stdio");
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
        let service = Server::new(jobs)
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
