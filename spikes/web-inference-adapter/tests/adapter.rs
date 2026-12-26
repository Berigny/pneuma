//! Synthetic router tests. Tower invokes the handler in process.

use axum::{body::Body, http::Request, http::StatusCode, Router};
use pneuma_web_inference_adapter::{
    checks::{check, CheckConfig},
    mock::MockProvider,
    server::{app, AppState},
    ChatRequest, Provider, ProviderError, RawCapture,
};
use serde_json::{json, Value};
use std::{
    error::Error,
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc,
    },
    time::Duration,
};
use tokio::time::Instant;
use tower::ServiceExt;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

fn router(provider: Arc<dyn Provider>, check_config: CheckConfig, max_attempts: u32) -> Router {
    app(Arc::new(AppState {
        provider,
        check_config,
        max_attempts,
    }))
}

fn chat(prompt: &str) -> Value {
    json!({
        "model": "mock-model",
        "messages": [{"role": "user", "content": prompt}]
    })
}

async fn submit(app: Router, body: impl Into<Body>) -> TestResult<(StatusCode, Value)> {
    let request = Request::post("/v1/chat/completions")
        .header("content-type", "application/json")
        .body(body.into())?;
    let response = app.oneshot(request).await?;
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 65536).await?;
    Ok((status, serde_json::from_slice(&bytes)?))
}

fn from_fixture() -> TestResult<Arc<MockProvider>> {
    Ok(Arc::new(MockProvider::from_file(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/responses.json"
    ))?))
}

fn assert_refusal(body: &Value, code: &str) {
    assert_eq!(body["choices"], json!([]));
    assert_eq!(body["error"]["why_not"], json!([code]));
    let meta = &body["pneuma_meta"];
    assert!(meta["provider"].is_string());
    assert!(meta["latency_ms"].is_u64());
    for field in [
        "raw_response_hash",
        "cleaned_response_hash",
        "capture_method",
        "browser",
        "model_requested",
        "model_reported",
    ] {
        assert!(meta.get(field).is_none(), "{field}");
    }
}

enum Step {
    Text(&'static str),
    Transient,
    Refused,
    Pending,
}

struct Script {
    steps: &'static [Step],
    calls: AtomicU32,
}

impl Script {
    fn new(steps: &'static [Step]) -> Arc<Self> {
        Arc::new(Self {
            steps,
            calls: AtomicU32::new(0),
        })
    }
}

#[async_trait::async_trait]
impl Provider for Script {
    fn name(&self) -> &str {
        "synthetic-provider/0"
    }

    fn kind(&self) -> &str {
        "mock"
    }

    fn thread_mode(&self) -> &str {
        "disposable"
    }

    async fn complete(&self, _: &ChatRequest, attempt: u32) -> Result<RawCapture, ProviderError> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        match &self.steps[(attempt - 1) as usize] {
            Step::Text(text) => Ok(RawCapture {
                text: (*text).into(),
                model_reported: Some("fixture-reported-model".into()),
                capture_method: Some(format!("fixture-attempt-{attempt}")),
                browser: None,
            }),
            Step::Transient => Err(ProviderError::Transient("private fixture transient".into())),
            Step::Refused => Err(ProviderError::Refused("private fixture refusal".into())),
            Step::Pending => std::future::pending().await,
        }
    }
}

#[tokio::test]
async fn fixture_completion_has_exact_provenance() -> TestResult {
    let app = router(from_fixture()?, CheckConfig::default(), 3);
    let (status, body) = submit(app.clone(), chat("hello").to_string()).await?;
    let (_, second) = submit(app, chat("hello").to_string()).await?;
    assert_eq!(status, StatusCode::OK);
    assert!(body["id"]
        .as_str()
        .is_some_and(|id| id.starts_with("chatcmpl-")));
    assert_ne!(body["id"], second["id"]);
    assert_eq!(body["object"], "chat.completion");
    assert!(body["created"].is_u64());
    assert_eq!(body["model"], "mock-model");
    assert_eq!(
        body["choices"],
        json!([{
            "index": 0,
            "message": {"role": "assistant", "content": "Hello from the mock provider."},
            "finish_reason": "stop"
        }])
    );

    let meta = &body["pneuma_meta"];
    assert_eq!(
        meta["provider"],
        concat!(
            "pneuma-web-inference-adapter-mock/",
            env!("CARGO_PKG_VERSION")
        )
    );
    assert_eq!(meta["provider_kind"], "mock");
    assert_eq!(meta["thread_mode"], "disposable");
    assert_eq!(meta["model_requested"], "mock-model");
    assert_eq!(meta["model_reported"], "mock-model");
    assert_eq!(meta["capture_method"], "mock");
    assert!(meta.get("browser").is_none());
    assert_eq!(meta["attempt"], 1);
    assert_eq!(meta["strategy"], "single");
    assert_eq!(
        meta["deterministic_checks"],
        json!({"nonempty": {"pass": true}})
    );
    assert_eq!(
        meta["raw_response_hash"],
        "sha256:e67a6076fd2a2476e462694cfae6bef5f4920688cd8337720de3801bb5e6cefe"
    );
    assert_eq!(
        meta["cleaned_response_hash"],
        "sha256:6570ac25e1965a22d3e3d0e2ed9d4871b64414368225d955159316bfd35daf95"
    );
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn transient_retries_are_request_local_and_back_off() -> TestResult {
    let app = router(from_fixture()?, CheckConfig::default(), 3);
    let start = Instant::now();
    let (first, second) = tokio::join!(
        submit(app.clone(), chat("retry").to_string()),
        submit(app, chat("retry").to_string())
    );
    for result in [first?, second?] {
        let (status, body) = result;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            body["choices"][0]["message"]["content"],
            "Recovered after transient failures."
        );
        assert_eq!(body["pneuma_meta"]["attempt"], 3);
        assert_eq!(body["pneuma_meta"]["strategy"], "retry");
        assert_eq!(body["pneuma_meta"]["latency_ms"], 1500);
    }
    assert_eq!(start.elapsed(), Duration::from_millis(1500));
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn failed_checks_retry_before_accepting() -> TestResult {
    let provider = Script::new(&[Step::Text("discarded word"), Step::Text("kept text")]);
    let config = CheckConfig {
        banned_terms: vec!["discarded".into()],
        ..CheckConfig::default()
    };
    let app = router(provider.clone(), config, 3);
    let (status, body) = submit(app, chat("try").to_string()).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(provider.calls.load(Ordering::Relaxed), 2);
    assert_eq!(body["model"], "fixture-reported-model");
    assert_eq!(body["choices"][0]["message"]["content"], "kept text");
    let meta = &body["pneuma_meta"];
    assert_eq!(meta["model_requested"], "mock-model");
    assert_eq!(meta["capture_method"], "fixture-attempt-2");
    assert_eq!(meta["deterministic_checks"]["banned_terms"]["pass"], true);
    assert_eq!(meta["latency_ms"], 500);
    assert!(!body.to_string().contains("discarded"));
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn rejected_drafts_and_check_terms_stay_private() -> TestResult {
    let provider = Script::new(&[
        Step::Text("fixture-marker plus words"),
        Step::Text("fixture-marker plus words"),
        Step::Text("fixture-marker plus words"),
    ]);
    let config = CheckConfig {
        required_terms: vec!["missing-term".into()],
        banned_terms: vec!["fixture-marker".into()],
        word_cap: Some(1),
        abstention_phrases: vec!["PLUS WORDS".into()],
        require_valid_json: true,
        ..CheckConfig::default()
    };
    let app = router(provider.clone(), config, 99);
    let (status, body) = submit(app, chat("try").to_string()).await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_refusal(&body, "checks-failed");
    assert_eq!(provider.calls.load(Ordering::Relaxed), 3);
    let meta = &body["pneuma_meta"];
    assert_eq!(meta["attempt"], 3);
    assert_eq!(meta["strategy"], "retry");
    assert_eq!(meta["latency_ms"], 1500);
    for (check, code) in [
        ("required_terms", "missing-required-term"),
        ("banned_terms", "banned-term"),
        ("word_cap", "word-cap-exceeded"),
        ("abstention_wording", "abstention-wording"),
        ("json_syntax", "invalid-json"),
    ] {
        assert_eq!(
            meta["deterministic_checks"][check],
            json!({"pass": false, "why_not": [code]})
        );
    }
    let serialized = body.to_string();
    for detail in ["fixture-marker", "missing-term", "plus words"] {
        assert!(!serialized.contains(detail));
    }
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn provider_refusal_stops_and_keeps_diagnostics_private() -> TestResult {
    let provider = Script::new(&[Step::Refused]);
    let app = router(provider.clone(), CheckConfig::default(), 3);
    let (status, body) = submit(app, chat("try").to_string()).await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_refusal(&body, "provider-refused");
    assert_eq!(provider.calls.load(Ordering::Relaxed), 1);
    assert_eq!(body["pneuma_meta"]["attempt"], 1);
    assert_eq!(body["pneuma_meta"]["latency_ms"], 0);
    assert!(!body.to_string().contains("private fixture refusal"));
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn terminal_provider_failure_does_not_reuse_earlier_checks() -> TestResult {
    let provider = Script::new(&[Step::Text(""), Step::Transient, Step::Transient]);
    let app = router(provider, CheckConfig::default(), 3);
    let (status, body) = submit(app, chat("try").to_string()).await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_refusal(&body, "provider-unavailable");
    assert_eq!(body["pneuma_meta"]["attempt"], 3);
    assert_eq!(body["pneuma_meta"]["deterministic_checks"], json!({}));
    assert!(!body.to_string().contains("private fixture transient"));
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn provider_timeouts_consume_the_attempt_budget() -> TestResult {
    let provider = Script::new(&[Step::Pending, Step::Pending, Step::Pending]);
    let app = router(provider.clone(), CheckConfig::default(), 3);
    let (status, body) = submit(app, chat("try").to_string()).await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_refusal(&body, "provider-timeout");
    assert_eq!(provider.calls.load(Ordering::Relaxed), 3);
    assert_eq!(body["pneuma_meta"]["latency_ms"], 31500);
    Ok(())
}

#[tokio::test]
async fn invalid_requests_do_not_call_provider_or_echo_input() -> TestResult {
    let provider = Script::new(&[]);
    let app = router(provider.clone(), CheckConfig::default(), 3);
    let mut stream = chat("fixture input");
    stream["stream"] = true.into();
    let mut sampling = chat("fixture input");
    sampling["max_tokens"] = 1.into();
    let mut unsupported_field = chat("fixture input");
    unsupported_field["fixture input"] = true.into();

    for (request, expected, code) in [
        (
            stream.to_string(),
            StatusCode::BAD_REQUEST,
            "unsupported-stream",
        ),
        (
            sampling.to_string(),
            StatusCode::BAD_REQUEST,
            "unsupported-parameter",
        ),
        (
            "{\"model\":\"fixture input\",\"messages\":[]}".into(),
            StatusCode::BAD_REQUEST,
            "invalid-request",
        ),
        (
            "{\"model\":\"fixture input\",\"messages\":".into(),
            StatusCode::BAD_REQUEST,
            "invalid-request",
        ),
        (
            unsupported_field.to_string(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid-request",
        ),
    ] {
        let (status, body) = submit(app.clone(), request).await?;
        assert_eq!(status, expected);
        assert_refusal(&body, code);
        assert_eq!(body["pneuma_meta"]["attempt"], 0);
        assert_eq!(body["pneuma_meta"]["strategy"], "not-attempted");
        assert!(!body.to_string().contains("fixture input"));
    }
    assert_eq!(provider.calls.load(Ordering::Relaxed), 0);
    Ok(())
}

#[tokio::test]
async fn unsupported_roles_are_refused_before_completion() -> TestResult {
    let provider = Script::new(&[Step::Text("Accepted text history.")]);
    let app = router(provider.clone(), CheckConfig::default(), 3);
    let request = json!({
        "model": "mock-model",
        "messages": [
            {"role": "system", "content": "fixture instruction"},
            {"role": "user", "content": "fixture question"},
            {"role": "assistant", "content": "fixture answer"}
        ]
    });

    for role in ["", "fixture-role", "tool", "User"] {
        let mut invalid = request.clone();
        invalid["messages"][2]["role"] = role.into();
        let (status, body) = submit(app.clone(), invalid.to_string()).await?;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_refusal(&body, "invalid-request");
        assert_eq!(body["pneuma_meta"]["attempt"], 0);
        assert_eq!(body["pneuma_meta"]["strategy"], "not-attempted");
        let serialized = body.to_string();
        assert!(!serialized.contains("fixture-role"));
        assert!(!serialized.contains("fixture answer"));
    }
    assert_eq!(provider.calls.load(Ordering::Relaxed), 0);

    let (status, body) = submit(app, request.to_string()).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(provider.calls.load(Ordering::Relaxed), 1);
    assert_eq!(body["choices"][0]["message"]["role"], "assistant");
    Ok(())
}

#[tokio::test]
async fn canned_notice_cannot_pass_default_checks() -> TestResult {
    let provider = Script::new(&[Step::Text("  Service unavailable. Try again.")]);
    let app = router(provider, CheckConfig::default(), 1);
    let (status, body) = submit(app, chat("try").to_string()).await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_refusal(&body, "checks-failed");
    assert_eq!(
        body["pneuma_meta"]["deterministic_checks"]["nonempty"],
        json!({"pass": false, "why_not": ["empty-response"]})
    );
    assert!(!body.to_string().contains("Try again"));
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn syntax_and_schema_are_separate() -> TestResult {
    let config: CheckConfig = serde_json::from_value(json!({
        "schema": {
            "type": "object",
            "required": ["labels"],
            "properties": {
                "labels": {"type": "array", "items": {"type": "string"}}
            },
            "additionalProperties": false
        }
    }))?;
    let syntax = CheckConfig {
        require_valid_json: true,
        ..CheckConfig::default()
    };

    let value = r#"{"labels": [4]}"#;
    assert_eq!(
        check(value, &syntax).keys().copied().collect::<Vec<_>>(),
        ["json_syntax", "nonempty"]
    );
    let wrong = check(value, &config);
    assert!(wrong["json_syntax"].pass);
    assert!(!wrong["schema_valid"].pass);
    assert!(!check("{}", &config)["schema_valid"].pass);
    assert!(!check(r#"{"labels": [], "extra": "value"}"#, &config)["schema_valid"].pass);
    assert!(check(r#"{"labels": ["a  b"]}"#, &config)["schema_valid"].pass);
    let invalid = check("not json", &config);
    assert!(!invalid["json_syntax"].pass);
    assert!(!invalid.contains_key("schema_valid"));

    let accepted = r#"{"labels": ["a  b"]}"#;
    let provider = Script::new(&[
        Step::Text(r#"{"labels": [4]}"#),
        Step::Text(r#"{"labels": ["a  b"]}"#),
    ]);
    let app = router(provider.clone(), config, 3);
    let (status, body) = submit(app, chat("labels").to_string()).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(provider.calls.load(Ordering::Relaxed), 2);
    assert_eq!(body["choices"][0]["message"]["content"], accepted);
    assert_eq!(
        body["pneuma_meta"]["deterministic_checks"]["schema_valid"]["pass"],
        true
    );
    assert_eq!(body["pneuma_meta"]["latency_ms"], 500);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn schema_rejects_duplicate_members_at_any_depth() -> TestResult {
    const ROOT: &str = r#"{"labels":[],"labels":[{"label":"valid last value"}]}"#;
    const NESTED: &str = r#"{"labels":[{"label":0,"label":"valid last value"}]}"#;
    const EXTRA: &str = r#"{"labels":[],"extra":[{"label":0,"\u006cabel":"same key"}]}"#;
    const ACCEPTED: &str = r#"{ "labels": [{ "label": "a  b" }, { "label": "c" }], "extra": [true, null, -2, 3, 4.5] }"#;
    const HASH: &str = "sha256:f9659dc0573a8dce2dc7048962a43e7e8c0e0d991a8e197377f8623034a464de";

    let config: CheckConfig = serde_json::from_value(json!({
        "schema": {
            "type": "object",
            "required": ["labels"],
            "properties": {
                "labels": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "required": ["label"],
                        "properties": {"label": {"type": "string"}}
                    }
                }
            }
        }
    }))?;

    let failed_schema = json!({"pass": false, "why_not": ["duplicate-json-member"]});
    for ambiguous in [ROOT, NESTED, EXTRA] {
        let checks = check(ambiguous, &config);
        assert!(checks["json_syntax"].pass);
        assert_eq!(
            serde_json::to_value(&checks["schema_valid"])?,
            failed_schema
        );
    }

    let provider = Script::new(&[Step::Text(EXTRA)]);
    let app = router(provider, config.clone(), 1);
    let (status, body) = submit(app, chat("labels").to_string()).await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_refusal(&body, "checks-failed");
    assert_eq!(
        body["pneuma_meta"]["deterministic_checks"]["schema_valid"],
        failed_schema
    );
    assert!(!body.to_string().contains("same key"));

    let provider = Script::new(&[Step::Text(ROOT), Step::Text(NESTED), Step::Text(ACCEPTED)]);
    let app = router(provider.clone(), config, 3);
    let (status, body) = submit(app, chat("labels").to_string()).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(provider.calls.load(Ordering::Relaxed), 3);
    assert_eq!(body["choices"][0]["message"]["content"], ACCEPTED);
    assert_eq!(body["pneuma_meta"]["raw_response_hash"], HASH);
    assert_eq!(body["pneuma_meta"]["cleaned_response_hash"], HASH);
    assert_eq!(
        body["pneuma_meta"]["deterministic_checks"]["schema_valid"],
        json!({"pass": true})
    );
    Ok(())
}

#[test]
fn unsupported_schema_features_fail_configuration() {
    for schema in [
        json!({"$ref": "#/definitions/label"}),
        json!({"type": "object", "additionalProperties": null}),
        json!({"type": "array", "items": null}),
        json!({"type": "string", "minLength": 1}),
        json!({"type": "integer"}),
    ] {
        assert!(serde_json::from_value::<CheckConfig>(json!({"schema": schema})).is_err());
    }
}
