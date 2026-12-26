//! Visible-browser demonstration of the browser-automation provider.
//!
//! Run from `spikes/web-inference-adapter`:
//!
//! ```sh
//! cargo run --locked --example browser_demo
//! ```
//!
//! An optional `PNEUMA_BROWSER_BIN` environment variable points to a specific
//! Chrome/Chromium binary.

use std::time::Duration;

use pneuma_web_inference_adapter::{
    api::{ChatRequest, Message},
    browser::{BrowserProvider, BrowserProviderConfig, CaptureStrategy},
    provider::Provider,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cfg = BrowserProviderConfig {
        headless: false,
        timeout: Duration::from_secs(30),
        strategy: CaptureStrategy::FetchSse,
        ..BrowserProviderConfig::default()
    };

    let provider = BrowserProvider::new(cfg);
    let req = ChatRequest {
        model: "synthetic".into(),
        messages: vec![Message {
            role: "user".into(),
            content: "hello".into(),
        }],
        stream: false,
        temperature: None,
        max_tokens: None,
    };

    eprintln!("Launching a visible Chrome window...");
    let capture = provider.complete(&req).await?;
    eprintln!("Captured text: {}", capture.text);
    eprintln!("Capture method: {:?}", capture.capture_method);
    Ok(())
}
