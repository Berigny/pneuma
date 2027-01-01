# E93-T01 · Compact exact retrieval

## Record

```record
trace = "ticket-walk/0"
subject = "task:exact-retrieval"
context = "epic-93"
goal = "Use the compact exact postings for scoped session and project candidates without changing stored kinds or the legacy snapshot format."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-93-01"
says = "Use the compact exact postings for scoped session and project candidates without changing stored kinds or the legacy snapshot format."
artifacts = [
  { path = "crates/pneuma-recall/src/index.rs" },
  { path = "crates/pneuma-recall/src/lib.rs" },
  { path = "spikes/local-http-api/Cargo.toml" },
  { path = "spikes/local-http-api/Cargo.lock" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/src/project.rs" },
  { path = "development/epics/epic-93-shared-retrieval/epic-93.contract.yaml" },
  { path = "development/epics/epic-93-shared-retrieval/findings/SYNTHESIS.md" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. Origin in the [owner decision](../../../../docs/decisions.md#foundation-first). See the [scope and controls](../findings/SYNTHESIS.md).

## Tasks

Use the compact exact postings for scoped session and project candidates without changing stored kinds or the legacy snapshot format. Preserve the E92 comparison, the sealed data boundary and current release rules.

## Acceptance criteria

- [ ] RULE-93-01. Use the compact exact postings for scoped session and project candidates without changing stored kinds or the legacy snapshot format.

## Verification

Exercise the normal case and withdrawal, missing authority or stale evidence. Keep the demonstration separate from passing CI evidence at the reviewed revision.

## Result

Awaiting independent evidence.
