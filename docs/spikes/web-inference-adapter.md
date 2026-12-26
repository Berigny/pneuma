# Web-inference adapter spike

[E61-T01](../../development/epics/epic-61-web-llm-adapter/tickets/E61-T01-adapter-spike.md): an isolated, modular spike that exposes a local `/v1/chat/completions` endpoint. It is a model backend, not a memory client: it returns text and provenance metadata, and it never writes to the Pneuma ledger.

The spike lives in `spikes/web-inference-adapter/` as its own Cargo workspace. It depends on no Pneuma workspace crate, so it can be developed, built and tested independently.

## Scope

- One HTTP endpoint: `POST /v1/chat/completions`.
- One `Provider` trait for swappable inference backends.
- One `MockProvider` for deterministic tests.
- One `BrowserProvider` (`E61-T02`) for synthetic local-page tests, with primary `fetch` SSE capture and a DOM-polling fallback.
- Deterministic checks (required terms, banned terms, word cap, abstention wording, JSON schema validity) with a bounded retry loop.
- Provenance metadata in every response.

What is intentionally out of scope:

- Streaming responses to the caller (`stream: true`).
- Real chat sites or accounts.
- Ledger writes, captures, or MCP tools.

## Running the spike

```sh
cd spikes/web-inference-adapter
cargo test --locked
cargo run --locked -- --fixture tests/fixtures/responses.json
```

### Browser provider tests

The browser tests in `tests/browser.rs` launch a local Chromium browser against `tests/fixtures/synthetic_chat.html`. They are marked `#[ignore]` so default `cargo test` and CI never run them. To run them on a machine with Chrome or Chromium installed:

```sh
cd spikes/web-inference-adapter
PNEUMA_BROWSER_BIN=/path/to/chrome cargo test --locked --test browser -- --ignored
```

The server binds to `127.0.0.1` on an OS-assigned port unless `PORT` is set.

## Protocol shape and metadata

The request follows the common chat-completions shape:

```json
{
  "model": "mock-model",
  "messages": [{"role": "user", "content": "hello"}],
  "stream": false
}
```

The response adds a non-standard `pneuma_meta` field:

```json
{
  "id": "chatcmpl-...",
  "object": "chat.completion",
  "created": 1735200000,
  "model": "mock-model",
  "choices": [...],
  "pneuma_meta": {
    "provider": "pneuma-web-inference-adapter-mock/0.1.0",
    "provider_kind": "mock",
    "thread_mode": "disposable",
    "model_requested": "mock-model",
    "attempt": 1,
    "strategy": "retry",
    "deterministic_checks": {
      "required_terms": {"pass": true},
      "banned_terms": {"pass": true},
      "word_cap": {"pass": true},
      "abstention_wording": {"pass": true},
      "schema_valid": {"pass": true}
    },
    "raw_response_hash": "sha256:...",
    "cleaned_response_hash": "sha256:...",
    "capture_method": "mock",
    "latency_ms": 12
  }
}
```

## Boundary with Pneuma

The spike does not import `pneuma-capture`, `pneuma-vault`, or any other workspace crate. A host client or future orchestrator calls the local endpoint and decides what to do with the text. Before anything is promoted into durable state, the caller must run its own deterministic governance checks; the adapter's checks are advisory and labelled as such.

## Safety rules

- No secrets, tokens or real conversations are stored in the repository.
- Default tests make no network call.
- The browser-automation provider (`E61-T02`) uses only a synthetic `file://` page and Chromium flags that block external DNS resolution and background networking.
