//! Mock provider for deterministic tests.
//!
//! Reads scripted responses from a JSON fixture and returns them based on the
//! requested model and prompt content. Supports deliberate transient failures
//! so the retry loop can be tested without a browser.

use crate::api::ChatRequest;
use crate::provider::{Provider, ProviderError, RawCapture};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// One scripted response entry.
#[derive(Clone, Debug, Deserialize)]
pub struct ScriptedResponse {
    pub model: String,
    #[serde(default)]
    pub prompt_contains: Option<String>,
    pub text: String,
    #[serde(default)]
    pub failures_before_ok: u32,
}

/// A provider backed by a fixture file.
pub struct MockProvider {
    name: String,
    responses: Vec<ScriptedResponse>,
    calls: Arc<Mutex<HashMap<String, u32>>>,
}

impl MockProvider {
    /// Load scripted responses from a JSON fixture.
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let bytes = fs::read_to_string(path).map_err(|e| format!("read fixture: {e}"))?;
        let responses: Vec<ScriptedResponse> =
            serde_json::from_str(&bytes).map_err(|e| format!("parse fixture: {e}"))?;
        Ok(Self {
            name: "pneuma-web-inference-adapter-mock/0.1.0".into(),
            responses,
            calls: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    /// Build a provider from an in-memory list. Useful in unit tests.
    pub fn from_responses(responses: Vec<ScriptedResponse>) -> Self {
        Self {
            name: "pneuma-web-inference-adapter-mock/0.1.0".into(),
            responses,
            calls: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn key(req: &ChatRequest) -> String {
        let prompt = req
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        format!("{}:{}", req.model, prompt)
    }
}

#[async_trait::async_trait]
impl Provider for MockProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn kind(&self) -> &str {
        "mock"
    }

    fn thread_mode(&self) -> &str {
        "disposable"
    }

    async fn complete(&self, req: &ChatRequest) -> Result<RawCapture, ProviderError> {
        let key = Self::key(req);
        let mut map = self
            .calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let count = map.entry(key.clone()).or_insert(0);
        *count += 1;
        let call_number = *count;
        drop(map);

        let prompt = req
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");

        for entry in &self.responses {
            let model_matches = entry.model == req.model;
            let prompt_matches = entry
                .prompt_contains
                .as_ref()
                .map(|s| prompt.contains(s))
                .unwrap_or(true);
            if model_matches && prompt_matches {
                if call_number <= entry.failures_before_ok {
                    return Err(ProviderError::Transient(format!(
                        "scripted failure {call_number}/{}",
                        entry.failures_before_ok
                    )));
                }
                return Ok(RawCapture {
                    text: entry.text.clone(),
                    model_reported: Some(entry.model.clone()),
                    capture_method: Some("mock".into()),
                });
            }
        }

        Err(ProviderError::Refused(
            "no scripted response matched the request".into(),
        ))
    }
}
