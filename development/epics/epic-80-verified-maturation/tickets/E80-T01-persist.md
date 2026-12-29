# E80-T01 · Persist verified use during capture

## Record

```record
trace = "ticket-walk/0"
subject = "task:persist"
context = "epic-80"
goal = "Owner request of 2026-12-29. Persist verified use during capture."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-80-01"
says = "Persist uses with the citing reply in the application vault and check grade counts after reopening, including refusal controls."
artifacts = [
  { path = "spikes/blind-recall/verified-maturation.md" },
  { path = "crates/pneuma-capture/src/verified.rs" },
  { path = "crates/pneuma-capture/src/capturer.rs" },
  { path = "crates/pneuma-capture/src/batch.rs" },
  { path = "crates/pneuma-capture/src/lib.rs" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/src/verified_use.rs" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "spikes/local-http-api/node/src/captureClient.js" },
  { path = "spikes/local-http-api/node/src/recallClient.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/test/verifiedUse.test.js" },
  { path = ".github/workflows/ci.yml" },
  { path = "development/epics/epic-80-verified-maturation/findings/01-measurements.md" }
]
checks = [
  { command = "cargo test --offline --locked --release -p pneuma-capture", by = "local" },
  { command = "cargo test --offline --locked --features trial-read --manifest-path spikes/local-http-api/Cargo.toml", by = "local" },
  { command = "node --test spikes/local-http-api/node/test/*.test.js", by = "local" },
  { command = "cargo test --offline --locked --manifest-path spikes/local-http-api/Cargo.toml", by = "local" },
  { command = "cargo clippy --offline --locked --manifest-path spikes/local-http-api/Cargo.toml --features trial-read --all-targets -- -D warnings", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-80.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#verified-maturation).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/verified-maturation.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-80-01. Persist uses with the citing reply in the application vault and check grade counts after reopening, including refusal controls.

## Verification

~~~sh
hence query explain ready-persist development/epics/epic-80-verified-maturation/epic-80-verified-maturation.spl
cargo test --offline --locked --release -p pneuma-capture
cargo test --offline --locked --features trial-read --manifest-path spikes/local-http-api/Cargo.toml
node --test spikes/local-http-api/node/test/*.test.js
~~~

## Result

Cold opens reproduced the source scores 120, 120, 192 and 336 in the scripted hook fixture. The separate two-server chat earned a citation with score zero. Historical recount after a flag remains outside the trial. See the [local measurements](../findings/01-measurements.md).
