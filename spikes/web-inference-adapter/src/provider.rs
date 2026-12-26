//! Inference provider and the metadata it reports for a capture.

use crate::api::{BrowserMeta, ChatRequest};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawCapture {
    pub text: String,
    pub model_reported: Option<String>,
    pub capture_method: Option<String>,
    pub browser: Option<BrowserMeta>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProviderError {
    /// A retry may help. The detail is private to the provider.
    Transient(String),
    /// Stop attempts for this request. The detail is private to the provider.
    Refused(String),
}

impl fmt::Display for ProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Transient(_) => "provider unavailable",
            Self::Refused(_) => "provider refused",
        })
    }
}

impl std::error::Error for ProviderError {}

#[async_trait::async_trait]
pub trait Provider: Send + Sync {
    fn name(&self) -> &str;
    fn kind(&self) -> &str;
    fn thread_mode(&self) -> &str;

    /// Produce raw text. Each request has its own one-based attempt number.
    /// A timed-out attempt is dropped, so a provider must handle cancellation.
    async fn complete(&self, req: &ChatRequest, attempt: u32) -> Result<RawCapture, ProviderError>;
}
