# E81-T01 · Replay historical uses after taint changes

## Record

```record
trace = "ticket-walk/0"
subject = "task:recount"
context = "epic-81"
goal = "Owner request of 2026-12-30. Replay historical uses after taint changes."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-81-01"
says = "Reconsider verified matches with later taint and person clearances, respecting the read cut, citation family and original observations."
artifacts = [
  { path = "spikes/blind-recall/recount-continuity.md" },
  { path = "crates/pneuma-state/src/state.rs" },
  { path = "crates/pneuma-state/src/fold.rs" },
  { path = "crates/pneuma-state/src/layers.rs" },
  { path = "crates/pneuma-state/src/due.rs" },
  { path = "crates/pneuma-capture/src/capturer.rs" },
  { path = "crates/pneuma-capture/src/verified.rs" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/src/verified_use.rs" },
  { path = "development/epics/epic-81-recount-continuity/findings/01-measurements.md" }
]
checks = [
  { command = "cargo test --offline --locked --features trial-read --manifest-path spikes/local-http-api/Cargo.toml", by = "local" },
  { command = "cargo test -p pneuma-state -p pneuma-capture --locked --offline --release", by = "local" },
  { command = "cargo clippy --release --offline -p pneuma-state -p pneuma-capture --all-targets --locked -- -D warnings", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-81.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#recount-continuity).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/recount-continuity.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-81-01. Reconsider verified matches with later taint and person clearances, respecting the read cut, citation family and original observations.

## Verification

~~~sh
hence query explain ready-recount development/epics/epic-81-recount-continuity/epic-81-recount-continuity.spl
cargo test --locked --features trial-read --manifest-path spikes/local-http-api/Cargo.toml --lib
~~~

## Result

Prefix replay and the cold open agreed at 336, 192 and 336. Erasure retained the previous decision. Recount cost at scale remains unmeasured. See the [local measurements](../findings/01-measurements.md).
