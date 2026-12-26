//! Chat-completions request and response types with adapter provenance.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Roles supported for text messages in the spike.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<Message>,
    #[serde(default)]
    pub stream: bool,
    pub temperature: Option<f64>,
    pub max_tokens: Option<u64>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Choice {
    pub index: u32,
    pub message: Message,
    pub finish_reason: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct CheckResult {
    pub pass: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why_not: Option<Vec<&'static str>>,
}

pub type CheckResults = BTreeMap<&'static str, CheckResult>;

/// Browser details reported by the disposable capture.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct BrowserMeta {
    pub engine: &'static str,
    pub version: String,
    pub headless: bool,
}

/// Provenance and checks reported by the adapter.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct PneumaMeta {
    pub provider: String,
    pub provider_kind: String,
    pub thread_mode: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_requested: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_reported: Option<String>,
    pub attempt: u32,
    pub strategy: &'static str,
    pub deterministic_checks: CheckResults,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_response_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cleaned_response_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capture_method: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub browser: Option<BrowserMeta>,
    pub latency_ms: u64,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct ChatResponse {
    pub id: String,
    pub object: &'static str,
    pub created: u64,
    pub model: String,
    pub choices: Vec<Choice>,
    pub pneuma_meta: PneumaMeta,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct RefusalBody {
    pub why: &'static str,
    pub why_not: Vec<&'static str>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct RefusalResponse {
    pub choices: Vec<Choice>,
    pub error: RefusalBody,
    pub pneuma_meta: PneumaMeta,
}
