//! Immutable synthetic fixtures for the mock provider.

use crate::api::ChatRequest;
use crate::provider::{Provider, ProviderError, RawCapture};
use serde::Deserialize;
use std::{fs, path::Path};

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptedResponse {
    pub model: String,
    pub prompt_contains: Option<String>,
    pub text: String,
    #[serde(default)]
    pub failures_before_ok: u32,
}

pub struct MockProvider {
    responses: Vec<ScriptedResponse>,
}

impl MockProvider {
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, &'static str> {
        let bytes = fs::read(path).map_err(|_| "could not read mock fixture")?;
        let responses = serde_json::from_slice(&bytes).map_err(|_| "invalid mock fixture")?;
        Ok(Self::from_responses(responses))
    }

    pub fn from_responses(responses: Vec<ScriptedResponse>) -> Self {
        Self { responses }
    }
}

#[async_trait::async_trait]
impl Provider for MockProvider {
    fn name(&self) -> &str {
        concat!(
            "pneuma-web-inference-adapter-mock/",
            env!("CARGO_PKG_VERSION")
        )
    }

    fn kind(&self) -> &str {
        "mock"
    }

    fn thread_mode(&self) -> &str {
        "disposable"
    }

    async fn complete(&self, req: &ChatRequest, attempt: u32) -> Result<RawCapture, ProviderError> {
        let prompt = req
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        let entry = self.responses.iter().find(|entry| {
            entry.model == req.model
                && entry
                    .prompt_contains
                    .as_ref()
                    .is_none_or(|term| prompt.contains(term))
        });
        let Some(entry) = entry else {
            return Err(ProviderError::Refused("no matching fixture".into()));
        };

        if attempt <= entry.failures_before_ok {
            return Err(ProviderError::Transient("scripted failure".into()));
        }
        Ok(RawCapture {
            text: entry.text.clone(),
            model_reported: Some(entry.model.clone()),
            capture_method: Some("mock".into()),
            browser: None,
        })
    }
}
