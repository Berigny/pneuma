//! Serve the isolated adapter on loopback.

use std::{fs, path::PathBuf, sync::Arc};

use clap::Parser;
use pneuma_web_inference_adapter::{
    browser::{BrowserProvider, Playwright},
    checks::CheckConfig,
    mock::MockProvider,
    retry::MAX_ATTEMPTS,
    server::{app, AppState},
    Provider,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// JSON fixture of synthetic mock responses.
    #[arg(long)]
    fixture: Option<PathBuf>,

    /// Run the bundled synthetic page in headless Chromium.
    #[arg(long, conflicts_with = "fixture")]
    synthetic_browser: bool,

    /// JSON configuration for deterministic checks.
    #[arg(long)]
    checks: Option<PathBuf>,

    /// Port to listen on. Defaults to an OS-assigned port.
    #[arg(long, env = "PORT")]
    port: Option<u16>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::filter::Targets::new()
                .with_target("pneuma_web_inference_adapter", tracing::Level::INFO),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let args = Args::parse();
    let provider: Arc<dyn Provider> = if args.synthetic_browser {
        Arc::new(BrowserProvider::new(Playwright::default()))
    } else {
        Arc::new(match args.fixture {
            Some(path) => MockProvider::from_file(path)?,
            None => MockProvider::from_responses(Vec::new()),
        })
    };
    let check_config = match args.checks {
        Some(path) => {
            let bytes = fs::read(path).map_err(|_| "could not read check configuration")?;
            serde_json::from_slice(&bytes).map_err(|_| "invalid check configuration")?
        }
        None => CheckConfig::default(),
    };
    let router = app(Arc::new(AppState {
        provider,
        check_config,
        max_attempts: MAX_ATTEMPTS,
    }));
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", args.port.unwrap_or(0))).await?;
    tracing::info!("listening on http://{}", listener.local_addr()?);
    axum::serve(listener, router).await?;
    Ok(())
}
