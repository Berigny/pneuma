# Web-inference adapter

This isolated spike serves `POST /v1/chat/completions` on loopback. A synthetic mock or opt-in Chromium provider supplies captures for deterministic checks, bounded retries and provenance reporting.

From this directory:

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt -- --check
cargo run --locked -- --fixture tests/fixtures/responses.json
```

Use `--checks` with a JSON file to enable term, word cap, abstention or JSON checks. The [protocol and verification notes](../../docs/spikes/web-inference-adapter.md) document the response fields, schema subset and retry timing. Default router tests run in-process with scripted drivers. See the same notes for the opt-in Chromium tests and visible synthetic demo.
