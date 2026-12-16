//! `pneuma-mcp-probe [--log LEVEL]`: the probe MCP server over stdio.
//! Exit 0 when the client closes the channel, 1 when the channel fails,
//! 2 on a usage error. Standard output carries only the protocol.

use std::process::ExitCode;

use pneuma_mcp_probe::server::Probe;
use pneuma_mcp_probe::{read, Args, USAGE};
use rmcp::ServiceExt;

fn main() -> ExitCode {
    let level = match read(std::env::args().skip(1)) {
        Args::Serve(level) => level,
        Args::Help => {
            eprintln!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Args::Usage(why) => {
            eprintln!("pneuma-mcp-probe: {why}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    pneuma_mcp_probe::log::install(level);
    tracing::info!("serving over stdio");
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("pneuma-mcp-probe: runtime: {}", e.kind());
            return ExitCode::from(1);
        }
    };
    let served = runtime.block_on(async move {
        let service = Probe::new()
            .serve(rmcp::transport::stdio())
            .await
            .map_err(|e| e.to_string())?;
        service.waiting().await.map_err(|e| e.to_string())
    });
    match served {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pneuma-mcp-probe: {e}");
            ExitCode::from(1)
        }
    }
}
