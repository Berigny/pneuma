//! Request and response types for the chat-completions protocol shape.
//!
//! This spike does not attesting to the correctness of any returned text.
//! It returns a response whose shape matches the protocol, plus a
//! `pneuma_meta` field that records provenance and deterministic-check
//! results for the caller to log as reported facts.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A single chat message.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Message {
    pub role: String,
    pub content: String,
}

/// Incoming request. Only the fields the spike needs are required; unknown
/// fields are refused by `deny_unknown_fields`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<Message>,
    #[serde(default)]
    pub stream: bool,
    #[serde(default)]
    pub temperature: Option<f64>,
    #[serde(default)]
    pub max_tokens: Option<u64>,
}

/// One choice in the response.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Choice {
    pub index: u32,
    pub message: Message,
    pub finish_reason: String,
}

/// Result of one deterministic check.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct CheckResult {
    pub pass: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why_not: Option<Vec<String>>,
}

/// A map of check names to results, used in `pneuma_meta`.
pub type CheckResults = std::collections::BTreeMap<String, CheckResult>;

/// Provenance and governance metadata returned with every response.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct PneumaMeta {
    pub provider: String,
    pub provider_kind: String,
    pub thread_mode: String,
    pub model_requested: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_reported: Option<String>,
    pub attempt: u32,
    pub strategy: String,
    pub deterministic_checks: BTreeMap<String, CheckResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_response_hash: Option<String>,
    pub cleaned_response_hash: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capture_method: Option<String>,
    pub latency_ms: u64,
    pub queue_wait_ms: u64,
}

/// Outgoing response. The `pneuma_meta` field is a non-standard extension.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct ChatResponse {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<Choice>,
    pub pneuma_meta: PneumaMeta,
}

/// A refusal response, returned as a tool-style error inside the normal
/// response shape with `finish_reason: "refused"`.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct RefusalBody {
    pub why: String,
    pub why_not: Vec<String>,
}
