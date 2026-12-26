# E61-T01 · Scaffold the isolated web-inference adapter

## Record

```record
trace = "ticket-walk/0"
subject = "task:adapter-spike"
context = "epic-61"
goal = "A self-contained web-inference adapter spike with a Provider trait, mock backend, deterministic checks, bounded retry, and a local /v1/chat/completions endpoint."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-61-01-isolated"
says = "The spike is isolated in spikes/web-inference-adapter/ with its own workspace and lock file; it builds without the workspace and its default tests make no network call."
artifacts = [
  { path = "spikes/web-inference-adapter/Cargo.toml" },
  { path = "spikes/web-inference-adapter/Cargo.lock" },
  { path = "spikes/web-inference-adapter/src/lib.rs" },
  { path = "spikes/web-inference-adapter/tests/adapter.rs" },
  { path = "spikes/web-inference-adapter/README.md" },
  { path = ".github/workflows/ci.yml" },
  { path = "tools/test_report.py" },
  { path = "tools/toolchain.py" },
  { path = "tools/tests/test_test_report.py" },
  { path = "tools/tests/test_toolchain.py" },
  { path = "docs/contracts/ci.md" }
]
checks = [
  { command = "cd spikes/web-inference-adapter && cargo test --locked --offline", by = "local" },
  { command = "cd spikes/web-inference-adapter && cargo clippy --locked --offline --all-targets -- -D warnings", by = "local" },
  { command = "cd spikes/web-inference-adapter && cargo fmt -- --check", by = "local" }
]

[[claim]]
id = "rule-61-02-endpoint"
says = "A local HTTP server serves /v1/chat/completions and returns a response whose shape matches the protocol, with provenance metadata in a pneuma_meta field."
artifacts = [
  { path = "spikes/web-inference-adapter/src/api.rs" },
  { path = "spikes/web-inference-adapter/src/main.rs" },
  { path = "docs/spikes/web-inference-adapter.md", section = "Protocol shape and metadata" },
  { path = "spikes/web-inference-adapter/src/server.rs" }
]
checks = [
  { command = "cd spikes/web-inference-adapter && cargo test --locked --test adapter", by = "local" }
]

[[claim]]
id = "rule-61-03-provider"
says = "A Provider trait abstracts the inference backend; a MockProvider passes deterministic checks and returns scripted responses for tests."
artifacts = [
  { path = "spikes/web-inference-adapter/src/provider.rs" },
  { path = "spikes/web-inference-adapter/src/mock.rs" }
]
checks = [
  { command = "cd spikes/web-inference-adapter && cargo test --locked --test adapter", by = "local" }
]

[[claim]]
id = "rule-61-04-checks-and-retry"
says = "Deterministic checks run before any response is returned; failures trigger a bounded retry loop."
artifacts = [
  { path = "spikes/web-inference-adapter/src/checks.rs" },
  { path = "spikes/web-inference-adapter/src/retry.rs" },
  { path = "spikes/web-inference-adapter/src/hygiene.rs" }
]
checks = [
  { command = "cd spikes/web-inference-adapter && cargo test --locked --test adapter", by = "local" }
]

[[claim]]
id = "rule-61-05-no-secrets"
says = "The spike records no token, secret or real conversation; synthetic fixtures only."
artifacts = [
  { path = "spikes/web-inference-adapter/tests/fixtures/responses.json" },
  { path = "spikes/web-inference-adapter/src/mock.rs" }
]
checks = [
  { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }
]
```

## Summary

**Role** engineer. **Target** a self-contained spike in `spikes/web-inference-adapter/` that exposes a local `/v1/chat/completions` endpoint, abstracts inference backends behind a `Provider` trait, runs deterministic checks, retries on failure, and ships a mock provider for tests. **Depends on** nothing.

## Tasks

1. Create `spikes/web-inference-adapter/` as its own Cargo workspace with its own `Cargo.lock`.
2. Define the request/response types for the chat-completions protocol shape.
3. Define a `Provider` trait with a single `complete` method and a `MockProvider` that returns scripted responses.
4. Implement free deterministic checks (required terms, banned terms, word cap, abstention wording, JSON schema validity).
5. Implement a bounded retry loop: up to 3 attempts with exponential backoff, returning the best response or a refusal.
6. Implement an `axum` HTTP server on `127.0.0.1:0` with one route: `POST /v1/chat/completions`.
7. Attach provenance metadata (`provider`, `provider_kind`, `thread_mode`, `attempt`, `strategy`, `deterministic_checks`, `raw_response_hash`, `cleaned_response_hash`, `latency_ms`) to every response in a `pneuma_meta` field.
8. Write tests that call the router directly through `tower::ServiceExt`, with no network and no real browser.
9. Add `docs/spikes/web-inference-adapter.md` describing the boundary and metadata schema.

## Acceptance criteria

- [ ] RULE-61-01. The spike is isolated in `spikes/web-inference-adapter/` with its own workspace and lock file; it builds without the workspace and its default tests make no network call.
- [ ] RULE-61-02. A local HTTP server serves `/v1/chat/completions` and returns a response whose shape matches the protocol, with provenance metadata in a `pneuma_meta` field.
- [ ] RULE-61-03. A `Provider` trait abstracts the inference backend; a `MockProvider` passes deterministic checks and returns scripted responses for tests.
- [ ] RULE-61-04. Deterministic checks run before any response is returned; failures trigger a bounded retry loop.
- [ ] RULE-61-05. The spike records no token, secret or real conversation; synthetic fixtures only.

## Verification

```sh
cd spikes/web-inference-adapter
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt -- --check
```

Use [the ticket procedure](../../../INITIATION.md). Open the record before implementation. Wire the spike's checks into an isolated CI job only when the owner asks; keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify each claim.

## Result

The isolated workspace passed 16 local tests, formatting and Clippy. Synthetic responses use a documented schema subset. The test clock measures retry delays and timeouts. No live provider, account or browser was exercised.
