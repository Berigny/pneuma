//! Local HTTP server for the web-inference adapter spike.
//!
//! Usage:
//!   cargo run --locked -- --fixture tests/fixtures/responses.json
//!
//! The server binds to 127.0.0.1 on an OS-assigned port unless `PORT` is set.
//! It exposes `/v1/chat/completions` and `/health`.

use std::sync::Arc;

use clap::Parser;
use pneuma_web_inference_adapter::{
    checks::CheckConfig,
    mock::MockProvider,
    server::{app, AppState},
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// Path to a JSON fixture of scripted mock responses.
    #[arg(long)]
    fixture: Option<String>,

    /// Port to listen on. Defaults to an OS-assigned port.
    #[arg(long, env = "PORT")]
    port: Option<u16>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let args = Args::parse();

    let provider: Arc<dyn pneuma_web_inference_adapter::Provider> = if let Some(path) = args.fixture
    {
        Arc::new(MockProvider::from_file(path)?)
    } else {
        Arc::new(MockProvider::from_responses(Vec::new()))
    };

    let state = Arc::new(AppState {
        provider,
        check_config: CheckConfig::default(),
        max_attempts: 3,
    });

    let app = app(state);
    let port = args.port.unwrap_or(0);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    let local_addr = listener.local_addr()?;
    tracing::info!("listening on http://{}", local_addr);

    axum::serve(listener, app).await?;
    Ok(())
}
