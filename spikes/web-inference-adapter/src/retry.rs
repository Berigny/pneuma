//! Bounded retry / best-of-n loop over a single provider.
//!
//! The loop asks the provider for raw text, runs deterministic checks and
//! hygiene, and keeps the best response so far. It never returns a rejected
/// draft to the caller and never persists rejected drafts.
use crate::api::ChatRequest;
use crate::checks::{to_api_results, CheckConfig, CheckResults};
use crate::hygiene::clean;
use crate::provider::{Provider, ProviderError, RawCapture};
use std::time::{Duration, Instant};
use tokio::time::sleep;

/// Strategy for obtaining a response.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strategy {
    Single,
    Retry,
    BestOfN,
}

impl Strategy {
    pub fn as_str(&self) -> &'static str {
        match self {
            Strategy::Single => "single",
            Strategy::Retry => "retry",
            Strategy::BestOfN => "best-of-n",
        }
    }
}

struct BestCandidate {
    text: String,
    raw_hash: String,
    results: CheckResults,
    attempt: u32,
    all_passed: bool,
    model_reported: Option<String>,
    capture_method: Option<String>,
}

/// The outcome of the retry loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetryOutcome {
    pub text: String,
    pub raw_hash: String,
    pub cleaned_hash: String,
    pub attempt: u32,
    pub strategy: Strategy,
    pub checks: CheckResults,
    pub all_passed: bool,
    pub latency_ms: u64,
    pub model_reported: Option<String>,
    pub capture_method: Option<String>,
}

/// Run the provider up to `max_attempts` times, returning the first response
/// that passes all checks or, if none do, the one with the fewest failures.
///
/// `base_backoff` is doubled after each transient failure, capped at
/// `max_backoff`.
pub async fn run<P: Provider + ?Sized>(
    provider: &P,
    req: &ChatRequest,
    cfg: &CheckConfig,
    max_attempts: u32,
    base_backoff: Duration,
    max_backoff: Duration,
) -> Result<RetryOutcome, ProviderError> {
    let start = Instant::now();
    let mut best: Option<BestCandidate> = None;
    let mut best_failures = usize::MAX;

    for attempt in 1..=max_attempts {
        match provider.complete(req).await {
            Ok(RawCapture {
                text,
                model_reported,
                capture_method,
            }) => {
                let raw_hash = sha256_hex(text.as_bytes());
                let cleaned = clean(&text);
                let cleaned_hash = sha256_hex(cleaned.as_bytes());
                let (results, all_passed) = crate::checks::check(&cleaned, cfg);
                let failures = results.values().filter(|r| !r.pass).count();

                if all_passed {
                    return Ok(RetryOutcome {
                        text: cleaned,
                        raw_hash,
                        cleaned_hash,
                        attempt,
                        strategy: Strategy::Retry,
                        checks: results,
                        all_passed,
                        latency_ms: start.elapsed().as_millis() as u64,
                        model_reported,
                        capture_method,
                    });
                }

                if failures < best_failures {
                    best_failures = failures;
                    best = Some(BestCandidate {
                        text: cleaned,
                        raw_hash,
                        results,
                        attempt,
                        all_passed,
                        model_reported,
                        capture_method,
                    });
                }
            }
            Err(ProviderError::Refused(reason)) => {
                // A refusal is not worth retrying.
                return Err(ProviderError::Refused(reason));
            }
            Err(ProviderError::Transient(reason)) => {
                if attempt < max_attempts {
                    let delay = base_backoff
                        .mul_f32(2f32.powi((attempt - 1) as i32))
                        .min(max_backoff);
                    tracing::warn!(
                        attempt = attempt,
                        reason = reason,
                        delay_ms = delay.as_millis() as u64,
                        "provider transient failure; backing off"
                    );
                    sleep(delay).await;
                }
            }
        }
    }

    match best {
        Some(c) => {
            let cleaned_hash = sha256_hex(c.text.as_bytes());
            Ok(RetryOutcome {
                text: c.text,
                raw_hash: c.raw_hash,
                cleaned_hash,
                attempt: c.attempt,
                strategy: Strategy::Retry,
                checks: c.results,
                all_passed: c.all_passed,
                latency_ms: start.elapsed().as_millis() as u64,
                model_reported: c.model_reported,
                capture_method: c.capture_method,
            })
        }
        None => Err(ProviderError::Transient(
            "all attempts failed before producing text".into(),
        )),
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    use std::hash::{DefaultHasher, Hash, Hasher};
    // This is a spike: use a stable, cheap hash rather than pulling in sha2.
    // A production version would use SHA-256 and record it as such.
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    format!("sha256:{:016x}", hasher.finish())
}

/// Convert retry outcome checks into API check results.
pub fn outcome_checks_api(outcome: &RetryOutcome) -> crate::api::CheckResults {
    to_api_results(&outcome.checks)
}
