# E81-T03 · Resume a captured session across restarts

## Record

```record
trace = "ticket-walk/0"
subject = "task:resume"
context = "epic-81"
goal = "Owner request of 2026-12-30. Resume a captured session across restarts."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-81-03"
says = "Recover a validated capture session and previous turn after restart without replaying receipts or multiplying credit."
artifacts = [
  { path = "spikes/blind-recall/recount-continuity.md" },
  { path = "crates/pneuma-capture/src/capturer.rs" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/src/verified_use.rs" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/test/verifiedUse.test.js" },
  { path = "crates/pneuma-capture/src/capturer/continuity.rs" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "spikes/local-http-api/node/src/recallClient.js" },
  { path = "spikes/local-http-api/public/app.js" },
  { path = "spikes/local-http-api/node/test/ui.test.js" },
  { path = "development/epics/epic-81-recount-continuity/findings/01-measurements.md" }
]
checks = [
  { command = "cargo test --offline --locked --features trial-read --manifest-path spikes/local-http-api/Cargo.toml", by = "local" },
  { command = "node --test spikes/local-http-api/node/test/*.test.js", by = "local" },
  { command = "cargo test --offline --locked --manifest-path spikes/local-http-api/Cargo.toml --lib", by = "local" },
  { command = "cargo clippy --offline --locked --manifest-path spikes/local-http-api/Cargo.toml --features trial-read --all-targets -- -D warnings", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-81.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#recount-continuity).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/recount-continuity.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-81-03. Recover a validated capture session and previous turn after restart without replaying receipts or multiplying credit.

## Verification

~~~sh
hence query explain ready-resume development/epics/epic-81-recount-continuity/epic-81-recount-continuity.spl
cargo test --offline --locked --features trial-read --manifest-path spikes/local-http-api/Cargo.toml
node --test spikes/local-http-api/node/test/*.test.js
~~~

## Result

A scripted chat survived a cold browser, server and bridge restart. The previous reply link and family counts persisted. A complete transcript was outside the trial. See the [local measurements](../findings/01-measurements.md).
