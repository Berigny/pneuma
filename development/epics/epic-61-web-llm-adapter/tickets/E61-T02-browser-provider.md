# E61-T02 · Browser-automation provider for the web-inference adapter

## Record

```record
trace = "ticket-walk/0"
subject = "task:browser-provider"
context = "epic-61"
goal = "A browser-automation Provider that captures a streamed reply from a synthetic local chat page and passes deterministic checks and hygiene."
commit = "e74cdf5c9b53089d7f57e40038aac52a263ceb56"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-61-02-browser-endpoint"
says = "The adapter serves /v1/chat/completions through a browser-automation provider and returns provenance metadata."
artifacts = [
  { path = "spikes/web-inference-adapter/src/api.rs", sha256 = "3b142b2309b6613a78e9c4fd050a371c7dcb6bad7a534d4fdb43cc6254eafc55" },
  { path = "spikes/web-inference-adapter/src/server.rs", sha256 = "ce4155d5b54033b881875d7eaec189083de7f3089e6cabcbbad289328c90efd1" },
  { path = "spikes/web-inference-adapter/src/main.rs", sha256 = "7a1c25184e352d30c1823964dc3324ce49047cec0066672fe21d4424281ca990" },
  { path = "docs/spikes/web-inference-adapter.md", sha256 = "061b1e70f0ed760e504dd9bbf598f2e20c775c54c6961d3c58d2db25392c780b" },
  { path = "spikes/web-inference-adapter/README.md", sha256 = "9817c8245ab5b1f3bb013982ea71cad60d45860d4a7dea5e071bc2359c6df30e" },
  { path = ".github/workflows/ci.yml", sha256 = "91e901cd865489d93ebc005a10a2f354fa955b2581824d87502cc123b6e05775" },
  { path = "spikes/web-inference-adapter/src/browser.rs", sha256 = "6a38e2ce6467572c5dacf63e0a09ee80cc6010edca9fd2f9350dbf57954bcfad" },
  { path = "spikes/web-inference-adapter/tests/browser.rs", sha256 = "40226f364324f40f7a105f3f9257a38a6a6b08f30724190beb88e0c6e748c41c" },
  { path = "spikes/web-inference-adapter/tests/fixtures/synthetic_chat.html", sha256 = "4b9e743cf373070a7535ac005082aa9e0203c8f6f4cc6e30414a935f2a05052c" }
]
captured = [
  { run = "51929143340", job = "adapter", test = "pneuma-web-inference-adapter::browser::browser_scripted_retries_then_reports_accepted_provenance", report = "0ef9f7ecb33c779799a480302c99e8c036933472c36a117b5275f0a769a30057" }
]
checks = [
  { command = "cd spikes/web-inference-adapter && cargo test --locked --offline -- --ignored --nocapture --test-threads=1", by = "local" },
  { command = "cd spikes/web-inference-adapter && cargo test --locked --test browser", by = "local" }
]

[[claim]]
id = "rule-61-03-browser-provider"
says = "A browser-automation provider implements the Provider trait."
artifacts = [
  { path = "spikes/web-inference-adapter/src/lib.rs", sha256 = "d654730ed43977c055ba8da00731db6f07c17d4a68edaad30d00da63b0cdcbbf" },
  { path = "spikes/web-inference-adapter/src/mock.rs", sha256 = "d62a6f7f70d308b3375b4a18339d82541f89c3ea9c5f531ed348d36518cdab2a" },
  { path = "spikes/web-inference-adapter/browser/driver.cjs", sha256 = "5427c1253acebeadd67ae22c75e22d628f2782d338b5f7cb91ba44c9dea24e54" },
  { path = "spikes/web-inference-adapter/examples/browser_demo.rs", sha256 = "49f9b19e8a4e24bb17edf659cc8c35902d4a133c785f4b63420ae1e22d5334ef" },
  { path = "spikes/web-inference-adapter/package.json", sha256 = "30fad1f00baf231e469c91b72e6dfc7f38fd43ead74ab7ba557b0195dbc86a79" },
  { path = "spikes/web-inference-adapter/package-lock.json", sha256 = "c13951c808104a0d6595bc4c90e8b0ba94d809f744b227ce1c13fc448dd5db36" },
  { path = "spikes/web-inference-adapter/src/browser.rs", sha256 = "6a38e2ce6467572c5dacf63e0a09ee80cc6010edca9fd2f9350dbf57954bcfad" },
  { path = "spikes/web-inference-adapter/src/provider.rs", sha256 = "8b5f82da5367f61f49e4fa272f1f0d6a323d833975cd92a7cf8308cb77225028" }
]
captured = [
  { run = "51929143340", job = "adapter", test = "pneuma-web-inference-adapter::browser::browser_scripted_retries_then_reports_accepted_provenance", report = "0ef9f7ecb33c779799a480302c99e8c036933472c36a117b5275f0a769a30057" },
  { run = "51929143340", job = "adapter", test = "pneuma-web-inference-adapter::browser::browser_scripted_refuses_unknown_inputs_before_driving", report = "0ef9f7ecb33c779799a480302c99e8c036933472c36a117b5275f0a769a30057" }
]
checks = [
  { command = "cd spikes/web-inference-adapter && cargo test --locked --test browser", by = "local" }
]

[[claim]]
id = "rule-61-04-browser-checks"
says = "Deterministic checks and bounded retries run on captured browser text."
artifacts = [
  { path = "spikes/web-inference-adapter/src/retry.rs", sha256 = "3afa2cebc9b92fe072a92645d29e19c1dee155e47c848b972fb33ebd7bc40a44" },
  { path = "spikes/web-inference-adapter/tests/adapter.rs", sha256 = "f9d86bfbf270ada16e706d301e3587b2cf27eb6229ca10d4d2f3001800bb4536" },
  { path = "spikes/web-inference-adapter/tests/browser.rs", sha256 = "40226f364324f40f7a105f3f9257a38a6a6b08f30724190beb88e0c6e748c41c" },
  { path = "spikes/web-inference-adapter/src/browser.rs", sha256 = "6a38e2ce6467572c5dacf63e0a09ee80cc6010edca9fd2f9350dbf57954bcfad" }
]
captured = [
  { run = "51929143340", job = "adapter", test = "pneuma-web-inference-adapter::browser::browser_scripted_refuses_failed_checks_within_attempt_cap", report = "0ef9f7ecb33c779799a480302c99e8c036933472c36a117b5275f0a769a30057" },
  { run = "51929143340", job = "adapter", test = "pneuma-web-inference-adapter::browser::browser_scripted_timeout_uses_adapter_budget", report = "0ef9f7ecb33c779799a480302c99e8c036933472c36a117b5275f0a769a30057" }
]
checks = [
  { command = "cd spikes/web-inference-adapter && cargo test --locked --test browser", by = "local" }
]

[[claim]]
id = "rule-61-05-synthetic-only"
says = "No real site or account is used; only the synthetic local page."
artifacts = [
  { path = "spikes/web-inference-adapter/browser/supervisor.ps1", sha256 = "c441045308725f8ee65dbf082f4e79d02e42433c66c8842c5a13494b4e8aa274" },
  { path = "spikes/web-inference-adapter/browser/supervisor.sh", sha256 = "e9d2e97ba8390ea693a9dbc3d03e5a9b0d970376e823c8e66a019d5146c96b57" },
  { path = "spikes/web-inference-adapter/src/browser/supervisor.rs", sha256 = "3fa826ebebb7b6d01389845b2f4db0502899330130911cde91704003d0d414b2" },
  { path = "spikes/web-inference-adapter/src/browser/tests.rs", sha256 = "1c294c0b4e7ebb0f5fa80a6e55ce6b5865f00938dbe6d9aaa3e3c89d5e5be7da" },
  { path = "spikes/web-inference-adapter/tests/fixtures/stalled_browser_worker.cjs", sha256 = "09375989503cd16371b01de596b5b701b22f47400d21ed3d8141708ba36d2626" },
  { path = "spikes/web-inference-adapter/browser/driver.cjs", sha256 = "5427c1253acebeadd67ae22c75e22d628f2782d338b5f7cb91ba44c9dea24e54" },
  { path = "spikes/web-inference-adapter/tests/browser.rs", sha256 = "40226f364324f40f7a105f3f9257a38a6a6b08f30724190beb88e0c6e748c41c" },
  { path = "spikes/web-inference-adapter/tests/fixtures/synthetic_chat.html", sha256 = "4b9e743cf373070a7535ac005082aa9e0203c8f6f4cc6e30414a935f2a05052c" }
]
captured = [
  { run = "51929143340", job = "adapter", test = "pneuma-web-inference-adapter::browser::browser_scripted_refuses_unknown_inputs_before_driving", report = "0ef9f7ecb33c779799a480302c99e8c036933472c36a117b5275f0a769a30057" },
  { run = "51929143340", job = "scan" }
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

- [x] RULE-61-02. The adapter serves `/v1/chat/completions` and returns a response with provenance metadata.
- [x] RULE-61-03. A browser-automation provider implements the `Provider` trait.
- [x] RULE-61-04. Deterministic checks and bounded retries run on the captured text.
- [x] RULE-61-05. No real site or account is used; only the synthetic local page.

## Verification

```sh
cd spikes/web-inference-adapter
cargo test --locked --test browser
```

Use [the ticket procedure](../../../INITIATION.md). Keep the browser test optional in CI until the owner approves a runner with the required browser installed.

## Result

The integration of [PR 98](https://github.com/Berigny/pneuma/pull/98) keeps the local chat page, completion marker and explicit visible demo. It uses a locked offline browser driver with bounded DOM reads and retains T01's endpoint, validation, refusals, hashes, checks and retries. No arbitrary host or profile is accepted.

On Windows, a local opt-in run with Chromium 159.0.8154.6 captured the accepted second attempt in 5,083 ms and refused the unfinished reply in 4,083 ms. After a forced stall, the third test verified that the worker, Chromium and the private profile were gone in 8,673 ms. These observations describe three scripted cases on one machine. The Linux process group, visible demo and network isolation at the operating system level remain unverified. The default CI job checks the provider with a scripted driver. It cannot establish browser availability, live inference quality or cross-platform timings. See [the synthetic provider instructions](../../../../docs/spikes/web-inference-adapter.md#synthetic-browser-provider).

[CI run 51929143340](https://github.com/Berigny/pneuma/actions/runs/51929143340) passed on main at e74cdf5. The CI adapter report covers the provider with a scripted driver and the default offline path. The three opt-in runs above cover the real synthetic page on Windows. The CI job does not launch Chromium.
