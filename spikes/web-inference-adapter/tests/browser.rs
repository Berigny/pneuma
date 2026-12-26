//! The default tests exercise the browser provider through Tower with a
//! scripted driver. The separate ignored tests launch the bundled fixture.

use axum::{body::Body, http::Request, http::StatusCode, Router};
use pneuma_web_inference_adapter::{
    browser::{BrowserProvider, DomCapture, DomDriver, Playwright, Scenario},
    checks::CheckConfig,
    server::{app, AppState},
    ProviderError,
};
use serde_json::{json, Value};
use std::{error::Error, sync::Arc};
use tower::ServiceExt;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

const RETRY_TEXT: &str = "Recovered after the retry loop.";
const RETRY_RAW: &str = "  Recovered after the retry loop.\nRelated searches: synthetic marker  ";
const BANNED: &str = "This reply contains the word forbidden for the check.";

enum Step {
    Done(&'static str),
    Pending,
}

struct Script {
    scenario: Scenario,
    steps: &'static [Step],
}

#[async_trait::async_trait]
impl DomDriver for Script {
    async fn read_done(
        &self,
        scenario: Scenario,
        attempt: u32,
    ) -> Result<DomCapture, ProviderError> {
        assert_eq!(scenario, self.scenario);
        match self.steps[(attempt - 1) as usize] {
            Step::Done(text) => Ok(DomCapture {
                text: text.into(),
                version: "scripted-version".into(),
                headless: true,
            }),
            Step::Pending => std::future::pending().await,
        }
    }
}

fn router(driver: impl DomDriver + 'static, max_attempts: u32) -> Router {
    app(Arc::new(AppState {
        provider: Arc::new(BrowserProvider::new(driver)),
        check_config: CheckConfig {
            banned_terms: vec!["forbidden".into()],
            ..CheckConfig::default()
        },
        max_attempts,
    }))
}

async fn submit(
    router: Router,
    model: &str,
    role: &str,
    scenario: &str,
) -> TestResult<(StatusCode, Value)> {
    let request = Request::post("/v1/chat/completions")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "model": model,
                "messages": [{"role": role, "content": scenario}]
            })
            .to_string(),
        ))?;
    let response = router.oneshot(request).await?;
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 65_536).await?;
    Ok((status, serde_json::from_slice(&bytes)?))
}

fn assert_refusal(body: &Value, reason: &str, attempt: u32) {
    assert_eq!(body["choices"], json!([]));
    assert_eq!(body["error"]["why_not"], json!([reason]));
    let meta = &body["pneuma_meta"];
    assert_eq!(meta["attempt"], attempt);
    assert_eq!(meta["provider_kind"], "browser-automation");
    assert!(meta["latency_ms"].is_u64());
    for field in [
        "model_requested",
        "model_reported",
        "capture_method",
        "browser",
        "raw_response_hash",
        "cleaned_response_hash",
    ] {
        assert!(meta.get(field).is_none(), "{field}");
    }
}

fn assert_accepted_retry(body: &Value) {
    assert_eq!(body["model"], "synthetic");
    assert_eq!(
        body["choices"][0]["message"],
        json!({
            "role": "assistant",
            "content": RETRY_TEXT,
        })
    );
    let meta = &body["pneuma_meta"];
    assert_eq!(meta["provider_kind"], "browser-automation");
    assert_eq!(meta["thread_mode"], "disposable");
    assert_eq!(meta["model_requested"], "synthetic");
    assert!(meta.get("model_reported").is_none());
    assert_eq!(meta["attempt"], 2);
    assert_eq!(meta["strategy"], "retry");
    assert_eq!(meta["capture_method"], "dom-poll");
    assert_eq!(meta["browser"]["engine"], "chromium");
    assert_eq!(meta["browser"]["headless"], true);
    assert_eq!(meta["deterministic_checks"]["banned_terms"]["pass"], true);
    assert_eq!(
        meta["raw_response_hash"],
        "sha256:6d6aff7880cfeadc57ea3535702cb75b60fa1610f13a168ce3a245527ef0b164"
    );
    assert_eq!(
        meta["cleaned_response_hash"],
        "sha256:25179f019ce185a529f1468103c4eae67ff5df9e875c7422ef1fa6b4031cfa9d"
    );
    assert!(!body.to_string().contains(BANNED));
}

#[tokio::test(start_paused = true)]
async fn browser_scripted_retries_then_reports_accepted_provenance() -> TestResult {
    let app = router(
        Script {
            scenario: Scenario::Retry,
            steps: &[Step::Done(BANNED), Step::Done(RETRY_RAW)],
        },
        3,
    );
    let (status, body) = submit(app, "synthetic", "user", "retry").await?;
    assert_eq!(status, StatusCode::OK);
    assert_accepted_retry(&body);
    assert_eq!(
        body["pneuma_meta"]["browser"]["version"],
        "scripted-version"
    );
    Ok(())
}

#[tokio::test]
async fn browser_scripted_refuses_unknown_inputs_before_driving() -> TestResult {
    let app = router(
        Script {
            scenario: Scenario::Hello,
            steps: &[],
        },
        3,
    );
    for (model, role, input, reason, attempt, expected) in [
        (
            "synthetic",
            "fixture-role",
            "hello",
            "invalid-request",
            0,
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "synthetic",
            "assistant",
            "hello",
            "provider-refused",
            1,
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        (
            "other",
            "user",
            "hello",
            "provider-refused",
            1,
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        (
            "synthetic",
            "user",
            "unknown fixture input",
            "provider-refused",
            1,
            StatusCode::SERVICE_UNAVAILABLE,
        ),
    ] {
        let (status, body) = submit(app.clone(), model, role, input).await?;
        assert_eq!(status, expected);
        assert_refusal(&body, reason, attempt);
        assert!(!body.to_string().contains("unknown fixture input"));
        assert!(!body.to_string().contains("fixture-role"));
    }
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn browser_scripted_refuses_failed_checks_within_attempt_cap() -> TestResult {
    let app = router(
        Script {
            scenario: Scenario::Banned,
            steps: &[Step::Done(BANNED), Step::Done(BANNED), Step::Done(BANNED)],
        },
        99,
    );
    let (status, body) = submit(app, "synthetic", "user", "banned").await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_refusal(&body, "checks-failed", 3);
    assert_eq!(
        body["pneuma_meta"]["deterministic_checks"]["banned_terms"],
        json!({"pass": false, "why_not": ["banned-term"]})
    );
    assert!(!body.to_string().contains(BANNED));
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn browser_scripted_timeout_uses_adapter_budget() -> TestResult {
    let app = router(
        Script {
            scenario: Scenario::Stall,
            steps: &[Step::Pending, Step::Pending, Step::Pending],
        },
        3,
    );
    let (status, body) = submit(app, "synthetic", "user", "stall").await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_refusal(&body, "provider-timeout", 3);
    assert_eq!(body["pneuma_meta"]["latency_ms"], 31_500);
    Ok(())
}

#[tokio::test]
#[ignore = "requires Node, locked playwright-core and installed Chromium"]
async fn browser_playwright_captures_bundled_reply_after_retry() -> TestResult {
    let app = router(Playwright::default(), 3);
    let (status, body) = submit(app, "synthetic", "user", "retry").await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_accepted_retry(&body);
    let version = body["pneuma_meta"]["browser"]["version"]
        .as_str()
        .ok_or("missing browser version")?;
    assert!(!version.is_empty());
    eprintln!(
        "chromium {version}, accepted retry in {} ms",
        body["pneuma_meta"]["latency_ms"]
    );
    Ok(())
}

#[tokio::test]
#[ignore = "requires Node, locked playwright-core and installed Chromium"]
async fn browser_playwright_withholds_incomplete_dom() -> TestResult {
    let app = router(Playwright::default(), 1);
    let (status, body) = submit(app, "synthetic", "user", "stall").await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_refusal(&body, "provider-unavailable", 1);
    assert!(!body.to_string().contains("Incomplete scripted reply."));
    eprintln!(
        "unfinished turn refused in {} ms",
        body["pneuma_meta"]["latency_ms"]
    );
    Ok(())
}
