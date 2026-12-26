//! Provider trait and response type.
//!
//! A Provider is a swappable inference backend. It receives a canonical
//! request and returns raw text plus capture metadata. It does not know
//! about the HTTP layer, deterministic checks, or retries.

use crate::api::ChatRequest;
use std::fmt;

/// Metadata about how a provider produced its raw text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawCapture {
    pub text: String,
    pub model_reported: Option<String>,
    pub capture_method: Option<String>,
}

/// Errors a provider may return.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProviderError {
    /// The provider could not produce text this time, but a retry may help.
    Transient(String),
    /// The provider will not produce text for this request.
    Refused(String),
}

impl fmt::Display for ProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProviderError::Transient(s) => write!(f, "transient: {s}"),
            ProviderError::Refused(s) => write!(f, "refused: {s}"),
        }
    }
}

impl std::error::Error for ProviderError {}

/// A backend that turns a chat request into raw captured text.
#[async_trait::async_trait]
pub trait Provider: Send + Sync {
    /// Human-readable provider name, including version.
    fn name(&self) -> &str;

    /// Provider kind for provenance metadata.
    fn kind(&self) -> &str;

    /// Thread mode: `disposable` or `persistent`.
    fn thread_mode(&self) -> &str;

    /// Produce raw text for the request. The caller runs checks and hygiene.
    async fn complete(&self, req: &ChatRequest) -> Result<RawCapture, ProviderError>;
}
