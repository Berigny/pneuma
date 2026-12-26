//! End-to-end tests of the adapter router using `tower::ServiceExt`.
//!
//! These tests make no network call and need no browser.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;

use pneuma_web_inference_adapter::{
    checks::CheckConfig,
    mock::{MockProvider, ScriptedResponse},
    server::{app, AppState},
};

fn test_state(
    responses: Vec<ScriptedResponse>,
    cfg: CheckConfig,
    max_attempts: u32,
) -> Arc<AppState> {
    Arc::new(AppState {
        provider: Arc::new(MockProvider::from_responses(responses)),
        check_config: cfg,
        max_attempts,
    })
}

fn chat_request(model: &str, content: &str) -> Result<Request<Body>, Box<dyn std::error::Error>> {
    Ok(Request::builder()
        .uri("/v1/chat/completions")
        .method("POST")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "model": model,
                "messages": [{"role": "user", "content": content}]
            })
            .to_string(),
        ))?)
}

#[tokio::test]
async fn mock_provider_returns_expected_text() -> Result<(), Box<dyn std::error::Error>> {
    let state = test_state(
        vec![ScriptedResponse {
            model: "mock-model".into(),
            prompt_contains: Some("hello".into()),
            text: "Hello from the mock provider.".into(),
            failures_before_ok: 0,
        }],
        CheckConfig::default(),
        1,
    );
    let app = app(state);
    let response = app.oneshot(chat_request("mock-model", "hello")?).await?;
    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
    let parsed: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(
        parsed["choices"][0]["message"]["content"],
        "Hello from the mock provider."
    );
    assert_eq!(parsed["pneuma_meta"]["provider_kind"], "mock");
    assert_eq!(parsed["pneuma_meta"]["attempt"], 1);
    Ok(())
}

#[tokio::test]
async fn retry_loop_recover_from_transient_failures() -> Result<(), Box<dyn std::error::Error>> {
    let state = test_state(
        vec![ScriptedResponse {
            model: "mock-model".into(),
            prompt_contains: Some("retry".into()),
            text: "Recovered after transient failures.".into(),
            failures_before_ok: 2,
        }],
        CheckConfig::default(),
        3,
    );
    let app = app(state);
    let response = app.oneshot(chat_request("mock-model", "retry")?).await?;
    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
    let parsed: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(
        parsed["choices"][0]["message"]["content"],
        "Recovered after transient failures."
    );
    assert_eq!(parsed["pneuma_meta"]["attempt"], 3);
    assert_eq!(parsed["pneuma_meta"]["strategy"], "retry");
    Ok(())
}

#[tokio::test]
async fn deterministic_check_failure_is_recorded() -> Result<(), Box<dyn std::error::Error>> {
    let state = test_state(
        vec![ScriptedResponse {
            model: "mock-model".into(),
            prompt_contains: Some("banned".into()),
            text: "This text contains the banned word placeholder.".into(),
            failures_before_ok: 0,
        }],
        CheckConfig {
            banned_terms: vec!["placeholder".into()],
            ..CheckConfig::default()
        },
        1,
    );
    let app = app(state);
    let response = app
        .oneshot(chat_request("mock-model", "banned word test")?)
        .await?;
    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
    let parsed: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(
        parsed["pneuma_meta"]["deterministic_checks"]["banned_terms"]["pass"],
        false
    );
    assert_eq!(parsed["choices"][0]["finish_reason"], "length");
    Ok(())
}
