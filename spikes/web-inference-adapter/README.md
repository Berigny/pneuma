# pneuma-web-inference-adapter

An isolated, modular spike for Pneuma: a local `/v1/chat/completions` endpoint backed by a swappable `Provider` trait, deterministic checks, bounded retries, and provenance metadata.

This crate is its own Cargo workspace. It does not depend on any Pneuma workspace crate and does not write to the Pneuma ledger.

## Quick start

```sh
cargo test --locked
cargo run --locked -- --fixture tests/fixtures/responses.json
```

## Layout

- `src/api.rs` — request/response types and `pneuma_meta` schema.
- `src/provider.rs` — `Provider` trait and `RawCapture`.
- `src/mock.rs` — `MockProvider` for deterministic tests.
- `src/checks.rs` — free deterministic checks.
- `src/hygiene.rs` — UI chrome and error-notice stripping.
- `src/retry.rs` — bounded retry loop.
- `src/server.rs` — axum HTTP server.
- `tests/adapter.rs` — end-to-end tests with no network.

## Design notes

- The adapter returns text only. The caller owns governance.
- Rejected drafts are never returned and never persisted.
- Streaming responses and browser automation are follow-up work.
