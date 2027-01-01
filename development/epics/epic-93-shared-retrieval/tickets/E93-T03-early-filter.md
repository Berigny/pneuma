# E93-T03 · Selective affinity

## Record

```record
trace = "ticket-walk/0"
subject = "task:early-filter"
context = "epic-93"
goal = "Intersect permitted subjects and postings before opening candidate bodies on reuse. Compare the resulting citations with the unfiltered control."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-93-03"
says = "Intersect permitted subjects and postings before opening candidate bodies on reuse. Compare the resulting citations with the unfiltered control."
artifacts = [
  { path = "spikes/local-http-api/src/verified_use.rs" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/public/app.js" },
  { path = "spikes/local-http-api/node/test/offlineSearch.test.js" },
  { path = "spikes/local-http-api/src/foundation.rs" },
  { path = "development/epics/epic-93-shared-retrieval/epic-93.contract.yaml" },
  { path = "development/epics/epic-93-shared-retrieval/findings/SYNTHESIS.md" }
]
checks = [
  { command = "cargo test --release --locked --offline --features trial-read --manifest-path spikes/local-http-api/Cargo.toml", by = "local" },
  { command = "npm test --prefix spikes/local-http-api/node", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. Origin in the [owner decision](../../../../docs/decisions.md#foundation-first). See the [scope and controls](../findings/SYNTHESIS.md).

## Tasks

Intersect permitted subjects and postings before opening candidate bodies on reuse. Compare the resulting citations with the unfiltered control. Preserve the E92 comparison, the sealed data boundary and current release rules.

## Acceptance criteria

- [ ] RULE-93-03. Intersect permitted subjects and postings before opening candidate bodies on reuse. Compare the resulting citations with the unfiltered control.

## Verification

Exercise the normal case and withdrawal, missing authority or stale evidence. Keep the demonstration separate from passing CI evidence at the reviewed revision.

## Result

Awaiting independent evidence.
