//! HTTP server and handler for the chat-completions endpoint.

use crate::api::{ChatRequest, ChatResponse, Choice, Message, PneumaMeta};
use crate::checks::CheckConfig;
use crate::provider::Provider;
use crate::retry::{outcome_checks_api, run as retry_run};
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::post,
    Router,
};
use serde_json::json;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Shared application state.
pub struct AppState {
    pub provider: Arc<dyn Provider>,
    pub check_config: CheckConfig,
    pub max_attempts: u32,
}

/// Build the axum router.
pub fn app(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/v1/chat/completions", post(completions))
        .route("/health", post(|| async { Json(json!({"status": "ok"})) }))
        .with_state(state)
}

async fn completions(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ChatRequest>,
) -> impl IntoResponse {
    let _start = std::time::Instant::now();
    let base = std::time::Duration::from_millis(500);
    let max_backoff = std::time::Duration::from_secs(8);

    match retry_run(
        state.provider.as_ref(),
        &req,
        &state.check_config,
        state.max_attempts,
        base,
        max_backoff,
    )
    .await
    {
        Ok(outcome) => {
            let created = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let meta = PneumaMeta {
                provider: state.provider.name().into(),
                provider_kind: state.provider.kind().into(),
                thread_mode: state.provider.thread_mode().into(),
                model_requested: req.model.clone(),
                model_reported: outcome.model_reported.clone(),
                attempt: outcome.attempt,
                strategy: outcome.strategy.as_str().into(),
                deterministic_checks: outcome_checks_api(&outcome),
                raw_response_hash: Some(outcome.raw_hash.clone()),
                cleaned_response_hash: outcome.cleaned_hash.clone(),
                capture_method: outcome.capture_method.clone(),
                latency_ms: outcome.latency_ms,
                queue_wait_ms: 0,
            };
            let response = ChatResponse {
                id: format!("chatcmpl-{}", uuid_placeholder()),
                object: "chat.completion".into(),
                created,
                model: req.model,
                choices: vec![Choice {
                    index: 0,
                    message: Message {
                        role: "assistant".into(),
                        content: outcome.text,
                    },
                    finish_reason: if outcome.all_passed {
                        "stop".into()
                    } else {
                        "length".into()
                    },
                }],
                pneuma_meta: meta,
            };
            (StatusCode::OK, Json(response)).into_response()
        }
        Err(e) => {
            let body = json!({
                "object": "chat.completion",
                "choices": [],
                "error": {
                    "why": e.to_string(),
                    "why_not": ["adapter-refused"],
                }
            });
            (StatusCode::SERVICE_UNAVAILABLE, Json(body)).into_response()
        }
    }
}

fn uuid_placeholder() -> String {
    // Spike placeholder: a stable, random-looking id is not needed for tests.
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}
