# E93-T05 · Verified use and grades

## Record

```record
trace = "ticket-walk/0"
subject = "task:evidence-use"
context = "epic-93"
goal = "Expose current evidence grades and tie use credit to delivered qualifying sources only. A declaration or a lookup cannot mature evidence."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-93-05"
says = "Expose current evidence grades and tie use credit to delivered qualifying sources only. A declaration or a lookup cannot mature evidence."
artifacts = [
  { path = "spikes/local-http-api/public/app.js" },
  { path = "spikes/local-http-api/node/src/reconfirmation.js" },
  { path = "spikes/local-http-api/node/test/reconfirmation.test.js" },
  { path = "spikes/local-http-api/node/src/chatSession.js" },
  { path = "spikes/local-http-api/node/test/chatSession.test.js" },
  { path = "spikes/local-http-api/src/foundation.rs" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/test/verifiedUse.test.js" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/src/verified_use.rs" },
  { path = "development/epics/epic-93-shared-retrieval/epic-93.contract.yaml" },
  { path = "development/epics/epic-93-shared-retrieval/findings/SYNTHESIS.md" }
]
checks = [
  { command = "node spikes/local-http-api/node/bench/reconfirmationPanel.mjs ORIGINAL_DIRECTORY", by = "local" },
  { command = "cargo test --release --locked --offline --features trial-read --manifest-path spikes/local-http-api/Cargo.toml", by = "local" },
  { command = "npm test --prefix spikes/local-http-api/node", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. Origin in the [owner decision](../../../../docs/decisions.md#foundation-first). See the [scope and controls](../findings/SYNTHESIS.md).

## Tasks

Expose current evidence grades and tie use credit to delivered qualifying sources only. A declaration or a lookup cannot mature evidence. Preserve the E92 comparison, the sealed data boundary and current release rules.

## Acceptance criteria

- [ ] RULE-93-05. Expose current evidence grades and tie use credit to delivered qualifying sources only. A declaration or a lookup cannot mature evidence.

## Verification

In fresh synthetic sessions, request a missing fact and preference, inspect the neutral hint and supply the new statement explicitly. Check that lookup grants no credit and the former value stays withheld after withdrawal or erasure.

Exercise the normal case and withdrawal, missing authority or stale evidence. Keep the demonstration separate from passing CI evidence at the reviewed revision.

## Result

Awaiting independent evidence.
