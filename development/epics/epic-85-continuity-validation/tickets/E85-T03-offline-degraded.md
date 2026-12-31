# E85-T03 · Offline recall and degraded mode

## Record

```record
trace = "ticket-walk/0"
subject = "task:offline-degraded"
context = "epic-85"
goal = "Owner direction of 2026-12-30. With no network, recall and explanation work without generation, and the degraded mode is labelled with E71's local-generation limit recorded."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-85-03"
says = "With no network, recall and explanation work without generation; the degraded mode is labelled, and the local-generation limit from E71 is recorded."
artifacts = [
  { path = ".github/workflows/ci.yml" },
  { path = "spikes/local-http-api/README.md" },
  { path = "development/epics/epic-85-continuity-validation/findings/01-runtime-boundaries.md" },
  { path = "spikes/local-http-api/src/verified_use.rs" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/public/onboarding.css" },
  { path = "spikes/local-http-api/public/onboarding.js" },
  { path = "spikes/local-http-api/public/app.js" },
  { path = "spikes/local-http-api/public/index.html" },
  { path = "spikes/local-http-api/node/test/offlineSearch.test.js" },
  { path = "spikes/local-http-api/node/test/ui.test.js" },
  { path = "spikes/local-http-api/node/src/recallClient.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/acceptance-macos.mjs" },
  { path = "development/epics/epic-71-early-selection/findings/07-measurements.md" }
]
checks = [
  { command = "cargo test --offline --locked --manifest-path spikes/local-http-api/Cargo.toml --features trial-read", by = "local" },
  { command = "node --test spikes/local-http-api/node/test/offlineSearch.test.js spikes/local-http-api/node/test/ui.test.js", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Target** the offline degraded mode. **Depends on** none.

## Tasks

1. With all external providers disabled, prove recall and explanation still answer from the vault with no network.
2. Label the degraded mode in the UI: generation needs a provider, recall does not.
3. Record E71's finding that the local model reproduced only four of 17 cleared answers as the local-generation limit, and never present degraded mode as parity.

## Acceptance criteria

- [ ] RULE-85-03. With no network, recall and explanation work without generation; the degraded mode is labelled, and the local-generation limit from E71 is recorded.

## Verification

~~~sh
cargo test --offline --locked --manifest-path spikes/local-http-api/Cargo.toml --features trial-read
cargo build --offline --locked --manifest-path spikes/local-http-api/Cargo.toml --features trial-read
# Set PNEUMA_VERIFIED_BRIDGE to the built binary and PNEUMA_UI_BROWSER to the browser channel.
node --test spikes/local-http-api/node/test/offlineSearch.test.js spikes/local-http-api/node/test/ui.test.js
~~~

## Result

The local browser searched a synthetic vault through the scoped bridge, displayed the matching text, identifier and search term, and left the conversation empty. The browser test permits only the local server and records every attempted external request. This is a browser traffic check. A process-wide disconnected drill and the separate macOS acceptance run remain open. Search has no generation fallback, issues no receipt and leaves a pending numbered turn usable. Excerpts can include past claims or replies. Present them as unverified history. The prior local generation result was four of seventeen cleared answers.
