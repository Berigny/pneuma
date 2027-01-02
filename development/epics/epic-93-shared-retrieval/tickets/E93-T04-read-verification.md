# E93-T04 · One check per immutable read

## Record

```record
trace = "ticket-walk/0"
subject = "task:read-verification"
context = "epic-93"
goal = "Share successful or failed source checks only within the same read and invalidate derived indexes on scope, position or authority changes."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-93-04"
says = "Share successful or failed source checks only within the same read and invalidate derived indexes on scope, position or authority changes."
artifacts = [
  { path = "spikes/local-http-api/src/custody.rs" },
  { path = "spikes/local-http-api/src/verified_use.rs" },
  { path = "spikes/local-http-api/src/session_read.rs" },
  { path = "crates/pneuma-vault/src/reads.rs" },
  { path = "crates/pneuma-vault/src/lib.rs" },
  { path = "crates/pneuma-vault/tests/reads.rs" },
  { path = "spikes/local-http-api/src/foundation.rs" },
  { path = "development/epics/epic-93-shared-retrieval/epic-93.contract.yaml" },
  { path = "development/epics/epic-93-shared-retrieval/findings/SYNTHESIS.md" }
]
checks = [
  { command = "cargo test --release --locked --offline --features trial-read --manifest-path spikes/local-http-api/Cargo.toml", by = "local" },
  { command = "cargo test --release --locked --offline -p pneuma-recall --test handles --test vectors -p pneuma-vault --test reads", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. Origin in the [owner decision](../../../../docs/decisions.md#foundation-first). See the [scope and controls](../findings/SYNTHESIS.md).

## Tasks

Share successful or failed source checks only within the same read and invalidate derived indexes on scope, position or authority changes. Preserve the E92 comparison, the sealed data boundary and current release rules.

## Acceptance criteria

- [ ] RULE-93-04. Share successful or failed source checks only within the same read and invalidate derived indexes on scope, position or authority changes.

## Verification

Verify sealed bytes come from the successful check itself. Repeat the damaged, restored and damaged-again control. Keep validation of historical carriers until a safe metadata-first replay has equivalent custody evidence.

Exercise the normal case and withdrawal, missing authority or stale evidence. Keep the demonstration separate from passing CI evidence at the reviewed revision.

## Result

Awaiting independent evidence.
