//! Bounded attempts at obtaining a capture that passes every applied check.

use crate::api::{BrowserMeta, ChatRequest, CheckResults};
use crate::checks::{check, CheckConfig};
use crate::hygiene::clean;
use crate::provider::{Provider, ProviderError};
use sha2::{Digest, Sha256};
use std::time::Duration;
use tokio::time::{sleep, timeout};

pub const MAX_ATTEMPTS: u32 = 3;
pub const ATTEMPT_TIMEOUT: Duration = Duration::from_secs(10);

pub struct Accepted {
    pub text: String,
    pub raw_hash: String,
    pub cleaned_hash: String,
    pub model_reported: Option<String>,
    pub capture_method: Option<String>,
    pub browser: Option<BrowserMeta>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    NoAttempts,
    ProviderRefused,
    ProviderUnavailable,
    ProviderTimeout,
    ChecksFailed,
}

pub struct RetryOutcome {
    pub result: Result<Accepted, Failure>,
    pub attempt: u32,
    pub checks: CheckResults,
}

/// Return the first accepted capture or the refusal from the terminal
/// attempt. The initial delay applies after either a failed check or a
/// transient provider failure, then doubles up to the configured cap.
pub async fn run<P: Provider + ?Sized>(
    provider: &P,
    req: &ChatRequest,
    cfg: &CheckConfig,
    max_attempts: u32,
    base_backoff: Duration,
    max_backoff: Duration,
) -> RetryOutcome {
    let max_attempts = max_attempts.min(MAX_ATTEMPTS);
    let mut delay = base_backoff.min(max_backoff);
    let mut outcome = RetryOutcome {
        result: Err(Failure::NoAttempts),
        attempt: 0,
        checks: CheckResults::new(),
    };

    for attempt in 1..=max_attempts {
        outcome.attempt = attempt;
        outcome.checks.clear();
        outcome.result = match timeout(ATTEMPT_TIMEOUT, provider.complete(req, attempt)).await {
            Ok(Ok(capture)) => {
                let cleaned = clean(&capture.text);
                outcome.checks = check(cleaned, cfg);
                if outcome.checks.values().all(|check| check.pass) {
                    Ok(Accepted {
                        text: cleaned.to_owned(),
                        raw_hash: sha256_hex(capture.text.as_bytes()),
                        cleaned_hash: sha256_hex(cleaned.as_bytes()),
                        model_reported: capture.model_reported,
                        capture_method: capture.capture_method,
                        browser: capture.browser,
                    })
                } else {
                    Err(Failure::ChecksFailed)
                }
            }
            Ok(Err(ProviderError::Refused(_))) => Err(Failure::ProviderRefused),
            Ok(Err(ProviderError::Transient(_))) => Err(Failure::ProviderUnavailable),
            Err(_) => Err(Failure::ProviderTimeout),
        };
        if outcome.result.is_ok() || matches!(outcome.result, Err(Failure::ProviderRefused)) {
            break;
        }
        if attempt < max_attempts {
            sleep(delay).await;
            delay = delay.saturating_mul(2).min(max_backoff);
        }
    }
    outcome
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut hash = String::with_capacity(71);
    hash.push_str("sha256:");
    for byte in Sha256::digest(bytes) {
        hash.push(char::from(digits[usize::from(byte >> 4)]));
        hash.push(char::from(digits[usize::from(byte & 15)]));
    }
    hash
}
