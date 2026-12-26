# E61-T02 · Browser-automation provider for the web-inference adapter

## Summary

**Role** engineer. **Target** a browser-automation `Provider` implementation that drives a synthetic local chat page, captures a streamed reply, and passes the same deterministic checks and hygiene as the mock provider. **Depends on** [E61-T01](E61-T01-adapter-spike.md).

## Tasks

1. Add a `BrowserProvider` that uses `playwright` (or an equivalent browser-automation library) to attach to a disposable context/tab.
2. Serve a synthetic local chat page from `tests/fixtures/synthetic_chat.html` with scripted replies.
3. Capture the reply by the primary path (`page.addInitScript` wrapping `fetch` and parsing SSE) or by a fallback path (CDP `Network.getResponseBody` or bounded DOM polling).
4. Run deterministic checks and hygiene on the captured text; retry up to the bounded limit if checks fail.
5. Record the capture method and browser metadata in `pneuma_meta`.
6. Add an integration test that runs the local page and asserts the captured response matches the scripted reply.

## Acceptance criteria

- [ ] RULE-61-02. The adapter serves `/v1/chat/completions` and returns a response with provenance metadata.
- [ ] RULE-61-03. A browser-automation provider implements the `Provider` trait.
- [ ] RULE-61-04. Deterministic checks and bounded retries run on the captured text.
- [ ] RULE-61-05. No real site or account is used; only the synthetic local page.

## Verification

```sh
cd spikes/web-inference-adapter
cargo test --locked --test browser
# With a local Chromium binary, the ignored browser tests can be run explicitly:
PNEUMA_BROWSER_BIN=/path/to/chrome cargo test --locked --test browser -- --ignored
```

Use [the ticket procedure](../../../INITIATION.md). Keep the browser test optional in CI until the owner approves a runner with the required browser installed.

## Result

Not started.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:browser-provider"
context = "epic-61"
goal = "A browser-automation Provider that captures a streamed reply from a synthetic local chat page and passes deterministic checks and hygiene."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-61-02-browser-endpoint"
says = "The adapter serves /v1/chat/completions through a browser-automation provider and returns provenance metadata."
artifacts = [{ path = "spikes/web-inference-adapter/src/browser.rs" },
             { path = "spikes/web-inference-adapter/src/server.rs" },
             { path = "spikes/web-inference-adapter/tests/browser.rs" },
             { path = "spikes/web-inference-adapter/tests/fixtures/synthetic_chat.html" }]
checks = [{ command = "cd spikes/web-inference-adapter && cargo test --locked", by = "local" }, { command = "PNEUMA_BROWSER_BIN=/Applications/Google Chrome.app/Contents/MacOS/Google Chrome cargo test --locked --test browser -- --ignored", by = "local" }]
captured = []

[[claim]]
id = "rule-61-04-browser-checks"
says = "Deterministic checks and bounded retries run on captured browser text."
artifacts = [{ path = "spikes/web-inference-adapter/src/browser.rs" }, { path = "spikes/web-inference-adapter/src/retry.rs" }]
checks = [{ command = "PNEUMA_BROWSER_BIN=/Applications/Google Chrome.app/Contents/MacOS/Google Chrome cargo test --locked --test browser browser_provider_runs_deterministic_checks_and_records_metadata -- --ignored", by = "local" }]
captured = []

[[claim]]
id = "rule-61-05-synthetic-only"
says = "No real site or account is used; only the synthetic local page."
artifacts = [{ path = "spikes/web-inference-adapter/tests/fixtures/synthetic_chat.html" }, { path = "spikes/web-inference-adapter/src/browser.rs" }]
checks = [{ command = "ls spikes/web-inference-adapter/tests/fixtures/synthetic_chat.html", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }]
captured = []
```
