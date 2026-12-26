# E61-T02 · Browser-automation provider for the web-inference adapter

## Record

```record
trace = "ticket-walk/0"
subject = "task:browser-provider"
context = "epic-61"
goal = "A browser-automation Provider that captures a streamed reply from a synthetic local chat page and passes deterministic checks and hygiene."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-61-02-browser-endpoint"
says = "The adapter serves /v1/chat/completions through a browser-automation provider and returns provenance metadata."
artifacts = [
  { path = "spikes/web-inference-adapter/src/api.rs" },
  { path = "spikes/web-inference-adapter/src/server.rs" },
  { path = "spikes/web-inference-adapter/src/main.rs" },
  { path = "docs/spikes/web-inference-adapter.md" },
  { path = "spikes/web-inference-adapter/README.md" },
  { path = ".github/workflows/ci.yml" },
  { path = "spikes/web-inference-adapter/src/browser.rs" },
  { path = "spikes/web-inference-adapter/tests/browser.rs" },
  { path = "spikes/web-inference-adapter/tests/fixtures/synthetic_chat.html" }
]
checks = [
  { command = "cd spikes/web-inference-adapter && cargo test --locked --offline -- --ignored --nocapture --test-threads=1", by = "local" },
  { command = "cd spikes/web-inference-adapter && cargo test --locked --test browser", by = "local" }
]

[[claim]]
id = "rule-61-03-browser-provider"
says = "A browser-automation provider implements the Provider trait."
artifacts = [
  { path = "spikes/web-inference-adapter/src/lib.rs" },
  { path = "spikes/web-inference-adapter/src/mock.rs" },
  { path = "spikes/web-inference-adapter/browser/driver.cjs" },
  { path = "spikes/web-inference-adapter/examples/browser_demo.rs" },
  { path = "spikes/web-inference-adapter/package.json" },
  { path = "spikes/web-inference-adapter/package-lock.json" },
  { path = "spikes/web-inference-adapter/src/browser.rs" },
  { path = "spikes/web-inference-adapter/src/provider.rs" }
]
checks = [
  { command = "cd spikes/web-inference-adapter && cargo test --locked --test browser", by = "local" }
]

[[claim]]
id = "rule-61-04-browser-checks"
says = "Deterministic checks and bounded retries run on captured browser text."
artifacts = [
  { path = "spikes/web-inference-adapter/src/retry.rs" },
  { path = "spikes/web-inference-adapter/tests/adapter.rs" },
  { path = "spikes/web-inference-adapter/tests/browser.rs" },
  { path = "spikes/web-inference-adapter/src/browser.rs" }
]
checks = [
  { command = "cd spikes/web-inference-adapter && cargo test --locked --test browser", by = "local" }
]

[[claim]]
id = "rule-61-05-synthetic-only"
says = "No real site or account is used; only the synthetic local page."
artifacts = [
  { path = "spikes/web-inference-adapter/browser/supervisor.ps1" },
  { path = "spikes/web-inference-adapter/browser/supervisor.sh" },
  { path = "spikes/web-inference-adapter/src/browser/supervisor.rs" },
  { path = "spikes/web-inference-adapter/src/browser/tests.rs" },
  { path = "spikes/web-inference-adapter/tests/fixtures/stalled_browser_worker.cjs" },
  { path = "spikes/web-inference-adapter/browser/driver.cjs" },
  { path = "spikes/web-inference-adapter/tests/browser.rs" },
  { path = "spikes/web-inference-adapter/tests/fixtures/synthetic_chat.html" }
]
checks = [
  { command = "ls spikes/web-inference-adapter/tests/fixtures/", by = "local" }
]
```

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
```

Use [the ticket procedure](../../../INITIATION.md). Keep the browser test optional in CI until the owner approves a runner with the required browser installed.

## Result

The integration of [PR 98](https://github.com/Berigny/pneuma/pull/98) keeps the local chat page, completion marker and explicit visible demo. It uses a locked offline browser driver with bounded DOM reads and retains T01's endpoint, validation, refusals, hashes, checks and retries. No arbitrary host or profile is accepted.

On Windows, a local opt-in run with Chromium 159.0.8154.6 captured the accepted second attempt in 5,083 ms and refused the unfinished reply in 4,083 ms. After a forced stall, the third test verified that the worker, Chromium and the private profile were gone in 8,673 ms. These observations describe three scripted cases on one machine. The Linux process group, visible demo and network isolation at the operating system level remain unverified. The default CI job checks the provider with a scripted driver. It cannot establish browser availability, live inference quality or cross-platform timings. See [the synthetic provider instructions](../../../../docs/spikes/web-inference-adapter.md#synthetic-browser-provider).
