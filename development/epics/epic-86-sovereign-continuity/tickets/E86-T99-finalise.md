# E86-T99 · Phase A exit gate

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-86"
goal = "Run the Phase A exit gate: custody, state-fold, rehydration and recovery with canaries and all listed failure cases, with exclusions recorded."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-86-99"
says = "The Phase A exit gate runs custody, state-fold, rehydration and recovery with canaries and all listed failure cases, with exclusions recorded."
artifacts = [
  { path = "development/epics/epic-86-sovereign-continuity/epic-86.contract.yaml" },
  { path = "docs/pneumeral-roadmap.md" }
]
checks = [{ command = "Not run: waits for E86-T01 to T04", by = "local" }]
captured = []
```

## Summary

**Role** reviewer. **Target** the Phase A exit gate review. **Depends on** E86-T01 to T04.

## Tasks

1. Plant identity and anchor canaries and prove erasure across logs, blobs, indexes, snapshots, exports and supported restores.
2. Demonstrate restart without transcript loss or turn reuse, and restore the same surviving state into an empty key store.
3. Record stale copies, same-length forks and missing witnesses as explicit failures, with every exclusion named.

## Acceptance criteria

- [ ] RULE-86-99. The Phase A exit gate runs custody, state-fold, rehydration and recovery with canaries and all listed failure cases, with exclusions recorded.

## Verification

```sh
HENCE_AGENT=reviewer hence task complete finalise development/epics/epic-86-sovereign-continuity/epic-86-sovereign-continuity.spl --agent reviewer
```

## Result

Not started.
