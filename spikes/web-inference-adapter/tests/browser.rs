//! Integration tests for the browser-automation provider.
//!
//! These tests launch a local Chromium browser against a synthetic `file://`
//! page. They are marked `#[ignore]` so default `cargo test` and CI runs that do
//! not have a browser installed never execute them. To run them explicitly on a
//! machine with Chrome or Chromium:
//!
//! ```sh
//! cd spikes/web-inference-adapter
//! PNEUMA_BROWSER_BIN=/path/to/chrome cargo test --locked --test browser -- --ignored
//! ```

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use pneuma_web_inference_adapter::{
    browser::{BrowserProvider, BrowserProviderConfig, CaptureStrategy},
    checks::CheckConfig,
    provider::Provider,
    server::{app, AppState},
};
use serde_json::json;
use tower::ServiceExt;

fn browser_bin() -> Option<String> {
    if let Ok(p) = std::env::var("PNEUMA_BROWSER_BIN") {
        return Some(p);
    }
    let candidates = [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
        "/usr/bin/chromium",
        "/usr/bin/chromium-browser",
        "/usr/bin/google-chrome",
    ];
    candidates
        .iter()
        .find(|p| std::path::Path::new(p).exists())
        .map(|s| s.to_string())
}

fn page_url() -> String {
    if let Ok(u) = std::env::var("PNEUMA_BROWSER_PAGE_URL") {
        return u;
    }
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    format!(
        "file://{}/tests/fixtures/synthetic_chat.html",
        manifest.display()
    )
}

#[tokio::test]
#[ignore = "requires a local Chromium binary"]
async fn browser_provider_captures_synthetic_reply() -> Result<(), Box<dyn std::error::Error>> {
    let bin = browser_bin().expect("set PNEUMA_BROWSER_BIN or install Chrome/Chromium");
    let cfg = BrowserProviderConfig {
        browser_bin: bin.into(),
        page_url: page_url(),
        timeout: Duration::from_secs(30),
        strategy: CaptureStrategy::FetchSse,
        ..BrowserProviderConfig::default()
    };
    let provider = BrowserProvider::new(cfg);
    let req = pneuma_web_inference_adapter::api::ChatRequest {
        model: "synthetic".into(),
        messages: vec![pneuma_web_inference_adapter::api::Message {
            role: "user".into(),
            content: "hello".into(),
        }],
        stream: false,
        temperature: None,
        max_tokens: None,
    };
    let cap = provider.complete(&req).await?;
    assert_eq!(cap.text, "Hello from the synthetic browser page.");
    assert_eq!(cap.capture_method.as_deref(), Some("fetch-sse-init-script"));
    assert_eq!(provider.kind(), "browser-automation");
    assert_eq!(provider.thread_mode(), "disposable");
    Ok(())
}

#[tokio::test]
#[ignore = "requires a local Chromium binary"]
async fn browser_provider_dom_poll_fallback() -> Result<(), Box<dyn std::error::Error>> {
    let bin = browser_bin().expect("set PNEUMA_BROWSER_BIN or install Chrome/Chromium");
    let cfg = BrowserProviderConfig {
        browser_bin: bin.into(),
        page_url: page_url(),
        timeout: Duration::from_secs(30),
        strategy: CaptureStrategy::DomPoll,
        ..BrowserProviderConfig::default()
    };
    let provider = BrowserProvider::new(cfg);
    let req = pneuma_web_inference_adapter::api::ChatRequest {
        model: "synthetic".into(),
        messages: vec![pneuma_web_inference_adapter::api::Message {
            role: "user".into(),
            content: "hello".into(),
        }],
        stream: false,
        temperature: None,
        max_tokens: None,
    };
    let cap = provider.complete(&req).await?;
    assert_eq!(cap.text, "Hello from the synthetic browser page.");
    assert_eq!(cap.capture_method.as_deref(), Some("dom-poll"));
    Ok(())
}

#[tokio::test]
#[ignore = "requires a local Chromium binary"]
async fn browser_provider_runs_deterministic_checks_and_records_metadata(
) -> Result<(), Box<dyn std::error::Error>> {
    let bin = browser_bin().expect("set PNEUMA_BROWSER_BIN or install Chrome/Chromium");
    let cfg = BrowserProviderConfig {
        browser_bin: bin.into(),
        page_url: page_url(),
        timeout: Duration::from_secs(30),
        strategy: CaptureStrategy::FetchSse,
        ..BrowserProviderConfig::default()
    };
    let state = Arc::new(AppState {
        provider: Arc::new(BrowserProvider::new(cfg)),
        check_config: CheckConfig {
            banned_terms: vec!["forbidden".into()],
            ..CheckConfig::default()
        },
        max_attempts: 2,
    });
    let app = app(state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/v1/chat/completions")
                .method("POST")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "model": "synthetic",
                        "messages": [{"role": "user", "content": "banned"}]
                    })
                    .to_string(),
                ))?,
        )
        .await?;
    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
    let parsed: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(parsed["pneuma_meta"]["provider_kind"], "browser-automation");
    assert_eq!(
        parsed["pneuma_meta"]["capture_method"],
        "fetch-sse-init-script"
    );
    assert_eq!(
        parsed["pneuma_meta"]["deterministic_checks"]["banned_terms"]["pass"],
        false
    );
    Ok(())
}
