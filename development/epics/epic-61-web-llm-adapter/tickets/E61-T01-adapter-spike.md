# E61-T01 · Scaffold the isolated web-inference adapter

## Record

```record
trace = "ticket-walk/0"
subject = "task:adapter-spike"
context = "epic-61"
goal = "A self-contained web-inference adapter spike with a Provider trait, mock backend, deterministic checks, bounded retry, and a local /v1/chat/completions endpoint."
commit = "ee518f72dc918c475fc725963bf388a679682ee0"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-61-01-isolated"
says = "The spike is isolated in spikes/web-inference-adapter/ with its own workspace and lock file; it builds without the workspace and its default tests make no network call."
artifacts = [
  { path = "spikes/web-inference-adapter/Cargo.toml", sha256 = "c5578bb87f22c57f9f90f9daf51ebb113069ca9d99d082d3121e4096859df8d5" },
  { path = "spikes/web-inference-adapter/Cargo.lock", sha256 = "4c6fd6dffbcbd0a5b0e21d0d4eab0bb8653116c081349f4c9d9109a6f7fcddaa" },
  { path = "spikes/web-inference-adapter/src/lib.rs", sha256 = "069e2596aa3586d584f404fb92d086b561095e0d24de6874293e0707d13dd283" },
  { path = "spikes/web-inference-adapter/tests/adapter.rs", sha256 = "ff03c6abb53e8bbef39352f491e5613508192d88e4531a17ec3db04cd4c245f9" },
  { path = "spikes/web-inference-adapter/README.md", sha256 = "68e1c6c72e4030a495e6f071253e3b10f3d6c4de224f9022bb66640bd2b77d98" },
  { path = ".github/workflows/ci.yml", sha256 = "0357888cde1456ca3f9aa678d2789fdd3939f43ef709f6d02df6fe653cf0bf20" },
  { path = "tools/test_report.py", sha256 = "21dc85f7fa3169b1b24a1968ed521aab3a216e318d08839da29f9a332204b75d" },
  { path = "tools/toolchain.py", sha256 = "dcd980321be0069f825a19a3ea76f94bb59d6ca3e16adac9185ae94fd7c64e83" },
  { path = "tools/tests/test_test_report.py", sha256 = "aa548cfb03967dc3517eee14d3abc7d9c1f69f267b3c063abbdef426c5e94ff3" },
  { path = "tools/tests/test_toolchain.py", sha256 = "0e9aee0475af187f331a9ac141ba6d78d91d09dea2c85d1ecc3b2f5fa78ccfe6" },
  { path = "docs/contracts/ci.md", sha256 = "ec2675e66f7af9f5458701a86e8c930333247eab3e1b3b3721268d5a537dc802" }
]
captured = [
  { run = "51921272287", job = "adapter", test = "pneuma-web-inference-adapter::adapter::fixture_completion_has_exact_provenance", report = "6ee72720ef6b535256d50e90a589aa3be8ae2555414a35fa1ce4698c60f2820a" },
  { run = "51921272287", job = "rust" }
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
  { path = "spikes/web-inference-adapter/src/api.rs", sha256 = "cfedce13a3766fc69977184fd0945f570bc3679c101f5d3f27d52b4cc4ebafe0" },
  { path = "spikes/web-inference-adapter/src/main.rs", sha256 = "77e2a3acd0ea43200b1653e1e1615c8d20ecb033cedc0bae6c692a0c3a489502" },
  { path = "docs/spikes/web-inference-adapter.md", section = "Protocol shape and metadata", sha256 = "594210b8f71381b045a43c134dd8f9a5fc1f5124435ea5b4827387a58376cf00" },
  { path = "spikes/web-inference-adapter/src/server.rs", sha256 = "ecaef6d236474b75f1dbbd44d1592af3dbabbe369cc203d859eb17cad3ddacc7" }
]
captured = [
  { run = "51921272287", job = "adapter", test = "pneuma-web-inference-adapter::adapter::fixture_completion_has_exact_provenance", report = "6ee72720ef6b535256d50e90a589aa3be8ae2555414a35fa1ce4698c60f2820a" },
  { run = "51921272287", job = "adapter", test = "pneuma-web-inference-adapter::adapter::unsupported_roles_are_refused_before_completion", report = "6ee72720ef6b535256d50e90a589aa3be8ae2555414a35fa1ce4698c60f2820a" }
]
checks = [
  { command = "cd spikes/web-inference-adapter && cargo test --locked --test adapter", by = "local" }
]

[[claim]]
id = "rule-61-03-provider"
says = "A Provider trait abstracts the inference backend; a MockProvider passes deterministic checks and returns scripted responses for tests."
artifacts = [
  { path = "spikes/web-inference-adapter/src/provider.rs", sha256 = "562a0fb37f80929e8920ece8b0ac375a347db0f4badbc83c301fd9639a12531b" },
  { path = "spikes/web-inference-adapter/src/mock.rs", sha256 = "71851041ed33606b8285f465110060f202d98f3977d1c52aea81912afa5d5ca7" }
]
captured = [
  { run = "51921272287", job = "adapter", test = "pneuma-web-inference-adapter::adapter::transient_retries_are_request_local_and_back_off", report = "6ee72720ef6b535256d50e90a589aa3be8ae2555414a35fa1ce4698c60f2820a" },
  { run = "51921272287", job = "adapter", test = "pneuma-web-inference-adapter::adapter::provider_refusal_stops_and_keeps_diagnostics_private", report = "6ee72720ef6b535256d50e90a589aa3be8ae2555414a35fa1ce4698c60f2820a" }
]
checks = [
  { command = "cd spikes/web-inference-adapter && cargo test --locked --test adapter", by = "local" }
]

[[claim]]
id = "rule-61-04-checks-and-retry"
says = "Deterministic checks run before any response is returned; failures trigger a bounded retry loop."
artifacts = [
  { path = "spikes/web-inference-adapter/src/checks.rs", sha256 = "2ee6e6f8b99a9dd6691b59be382a5e854c96a6e19f5d195bda17b90bbe004a93" },
  { path = "spikes/web-inference-adapter/src/retry.rs", sha256 = "7cb74d2b5f6bc57852849d6ba5a498bb17901877887c5ee2775f33e3a677f0e2" },
  { path = "spikes/web-inference-adapter/src/hygiene.rs", sha256 = "33c1bc0bf7d9eb8f9a62c2455282b6ec9478f80427788505b20b5f69c9dea919" }
]
captured = [
  { run = "51921272287", job = "adapter", test = "pneuma-web-inference-adapter::adapter::schema_rejects_duplicate_members_at_any_depth", report = "6ee72720ef6b535256d50e90a589aa3be8ae2555414a35fa1ce4698c60f2820a" },
  { run = "51921272287", job = "adapter", test = "pneuma-web-inference-adapter::adapter::syntax_and_schema_are_separate", report = "6ee72720ef6b535256d50e90a589aa3be8ae2555414a35fa1ce4698c60f2820a" },
  { run = "51921272287", job = "adapter", test = "pneuma-web-inference-adapter::adapter::failed_checks_retry_before_accepting", report = "6ee72720ef6b535256d50e90a589aa3be8ae2555414a35fa1ce4698c60f2820a" },
  { run = "51921272287", job = "adapter", test = "pneuma-web-inference-adapter::adapter::provider_timeouts_consume_the_attempt_budget", report = "6ee72720ef6b535256d50e90a589aa3be8ae2555414a35fa1ce4698c60f2820a" }
]
checks = [
  { command = "cd spikes/web-inference-adapter && cargo test --locked --test adapter", by = "local" }
]

[[claim]]
id = "rule-61-05-no-secrets"
says = "The spike records no token, secret or real conversation; synthetic fixtures only."
artifacts = [
  { path = "spikes/web-inference-adapter/tests/fixtures/responses.json", sha256 = "9db30b461ddcc5acb18336c9cb184448ee7be8002496143f15a52fa4ac549894" },
  { path = "spikes/web-inference-adapter/src/mock.rs", sha256 = "71851041ed33606b8285f465110060f202d98f3977d1c52aea81912afa5d5ca7" }
]
captured = [
  { run = "51921272287", job = "scan" },
  { run = "51921272287", job = "adapter", test = "pneuma-web-inference-adapter::adapter::rejected_drafts_and_check_terms_stay_private", report = "6ee72720ef6b535256d50e90a589aa3be8ae2555414a35fa1ce4698c60f2820a" },
  { run = "51921272287", job = "adapter", test = "pneuma-web-inference-adapter::adapter::invalid_requests_do_not_call_provider_or_echo_input", report = "6ee72720ef6b535256d50e90a589aa3be8ae2555414a35fa1ce4698c60f2820a" }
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

- [x] RULE-61-01. The spike is isolated in `spikes/web-inference-adapter/` with its own workspace and lock file; it builds without the workspace and its default tests make no network call.
- [x] RULE-61-02. A local HTTP server serves `/v1/chat/completions` and returns a response whose shape matches the protocol, with provenance metadata in a `pneuma_meta` field.
- [x] RULE-61-03. A `Provider` trait abstracts the inference backend; a `MockProvider` passes deterministic checks and returns scripted responses for tests.
- [x] RULE-61-04. Deterministic checks run before any response is returned; failures trigger a bounded retry loop.
- [x] RULE-61-05. The spike records no token, secret or real conversation; synthetic fixtures only.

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

[CI run 51921272287](https://github.com/Berigny/pneuma/actions/runs/51921272287) passed on main at ee518f7. The adapter report covers exact provenance, rejected input roles, duplicate fields, failed checks, retries and refusal privacy. The scan and the toolchain checks cover the tracked sources and reporting configuration. Browser behavior needs separate evidence.
