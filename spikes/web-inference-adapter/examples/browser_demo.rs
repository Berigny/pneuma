//! Show one bundled synthetic reply through the adapter checks.
//! Run cargo run --locked --example browser_demo -- --show.

use axum::{body::Body, http::Request};
use pneuma_web_inference_adapter::{
    browser::{BrowserProvider, Playwright},
    checks::CheckConfig,
    retry::MAX_ATTEMPTS,
    server::{app, AppState},
};
use std::sync::Arc;
use tower::ServiceExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if !std::env::args().skip(1).eq(["--show"]) {
        return Err("Pass --show to launch the visible synthetic browser demo.".into());
    }

    let router = app(Arc::new(AppState {
        provider: Arc::new(BrowserProvider::new(Playwright::visible_demo())),
        check_config: CheckConfig {
            required_terms: vec!["Hello".into()],
            ..CheckConfig::default()
        },
        max_attempts: MAX_ATTEMPTS,
    }));
    let request = Request::post("/v1/chat/completions")
        .header("content-type", "application/json")
        .body(Body::from(
            r#"{"model":"synthetic","messages":[{"role":"user","content":"hello"}]}"#,
        ))?;
    let response = router.oneshot(request).await?;
    if !response.status().is_success() {
        return Err("The synthetic browser demo did not return an accepted reply.".into());
    }
    let bytes = axum::body::to_bytes(response.into_body(), 65_536).await?;
    eprintln!("{}", std::str::from_utf8(&bytes)?);
    Ok(())
}
