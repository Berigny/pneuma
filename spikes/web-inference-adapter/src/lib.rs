//! An isolated, modular web-inference adapter spike for Pneuma.
//!
//! Exposes a local `/v1/chat/completions` endpoint, abstracts inference
//! backends behind a `Provider` trait, runs deterministic checks, retries on
//! failure, and returns text with provenance metadata. It does not write to
//! the Pneuma ledger and depends on no workspace crate.

pub mod api;
pub mod browser;
pub mod checks;
pub mod hygiene;
pub mod mock;
pub mod provider;
pub mod retry;
pub mod server;

pub use api::{ChatRequest, ChatResponse, Message, PneumaMeta};
pub use provider::{Provider, ProviderError, RawCapture};
