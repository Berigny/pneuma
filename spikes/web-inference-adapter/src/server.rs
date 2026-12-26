//! Router and chat-completions handler for the local adapter.

use crate::api::{
    ChatRequest, ChatResponse, Choice, Message, PneumaMeta, RefusalBody, RefusalResponse, Role,
};
use crate::checks::CheckConfig;
use crate::provider::Provider;
use crate::retry::{self, Failure};
use axum::{
    extract::{rejection::JsonRejection, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::time::Instant;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

pub struct AppState {
    pub provider: Arc<dyn Provider>,
    pub check_config: CheckConfig,
    pub max_attempts: u32,
}

pub fn app(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/v1/chat/completions", post(completions))
        .with_state(state)
}

async fn completions(
    State(state): State<Arc<AppState>>,
    request: Result<Json<ChatRequest>, JsonRejection>,
) -> Response {
    let start = Instant::now();
    let mut meta = PneumaMeta {
        provider: state.provider.name().into(),
        provider_kind: state.provider.kind().into(),
        thread_mode: state.provider.thread_mode().into(),
        model_requested: None,
        model_reported: None,
        attempt: 0,
        strategy: "not-attempted",
        deterministic_checks: Default::default(),
        raw_response_hash: None,
        cleaned_response_hash: None,
        capture_method: None,
        browser: None,
        latency_ms: 0,
    };
    let Json(req) = match request {
        Ok(req) => req,
        Err(error) => {
            return refuse(
                error.status(),
                "The request could not be read as a chat request.",
                "invalid-request",
                meta,
                start,
            );
        }
    };
    if req.model.trim().is_empty() || req.messages.is_empty() {
        return refuse(
            StatusCode::BAD_REQUEST,
            "A model and at least one message are required.",
            "invalid-request",
            meta,
            start,
        );
    }
    if req.stream {
        return refuse(
            StatusCode::BAD_REQUEST,
            "Streaming is unavailable in this spike.",
            "unsupported-stream",
            meta,
            start,
        );
    }
    if req.temperature.is_some() || req.max_tokens.is_some() {
        return refuse(
            StatusCode::BAD_REQUEST,
            "Generation parameters are unavailable in this spike.",
            "unsupported-parameter",
            meta,
            start,
        );
    }

    let outcome = retry::run(
        state.provider.as_ref(),
        &req,
        &state.check_config,
        state.max_attempts,
        Duration::from_millis(500),
        Duration::from_secs(8),
    )
    .await;

    meta.attempt = outcome.attempt;
    meta.strategy = match outcome.attempt {
        0 => "not-attempted",
        1 => "single",
        _ => "retry",
    };
    meta.deterministic_checks = outcome.checks;
    let accepted = match outcome.result {
        Ok(capture) => capture,
        Err(failure) => {
            let (why, code) = match failure {
                Failure::NoAttempts => ("No attempts are configured.", "no-attempts-configured"),
                Failure::ProviderRefused => {
                    ("The provider refused the request.", "provider-refused")
                }
                Failure::ProviderUnavailable => (
                    "The provider could not complete the request.",
                    "provider-unavailable",
                ),
                Failure::ProviderTimeout => ("The provider timed out.", "provider-timeout"),
                Failure::ChecksFailed => {
                    ("The response failed deterministic checks.", "checks-failed")
                }
            };
            return refuse(StatusCode::SERVICE_UNAVAILABLE, why, code, meta, start);
        }
    };

    let model = accepted
        .model_reported
        .clone()
        .unwrap_or_else(|| req.model.clone());
    meta.model_requested = Some(req.model);
    meta.model_reported = accepted.model_reported;
    meta.capture_method = accepted.capture_method;
    meta.browser = accepted.browser;
    meta.raw_response_hash = Some(accepted.raw_hash);
    meta.cleaned_response_hash = Some(accepted.cleaned_hash);
    meta.latency_ms = elapsed_ms(start);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let seq = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let id = format!("chatcmpl-{}-{}-{seq}", std::process::id(), now.as_nanos());

    Json(ChatResponse {
        id,
        object: "chat.completion",
        created: now.as_secs(),
        model,
        choices: vec![Choice {
            index: 0,
            message: Message {
                role: Role::Assistant,
                content: accepted.text,
            },
            finish_reason: "stop",
        }],
        pneuma_meta: meta,
    })
    .into_response()
}

fn refuse(
    status: StatusCode,
    why: &'static str,
    code: &'static str,
    mut meta: PneumaMeta,
    start: Instant,
) -> Response {
    meta.latency_ms = elapsed_ms(start);
    (
        status,
        Json(RefusalResponse {
            choices: Vec::new(),
            error: RefusalBody {
                why,
                why_not: vec![code],
            },
            pneuma_meta: meta,
        }),
    )
        .into_response()
}

fn elapsed_ms(start: Instant) -> u64 {
    u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX)
}
