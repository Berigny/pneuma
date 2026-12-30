# E84-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-84"
goal = "Review the registry and rehydration against Epic 85's continuity scenarios and record every exclusion."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-75-99"
says = "The review checks the registry, routing and rehydration against Epic 85's scenarios, with every exclusion recorded."
artifacts = [
  { path = "development/epics/epic-84-model-orchestration/epic-84.contract.yaml" },
  { path = "development/epics/epic-84-model-orchestration/findings/SYNTHESIS.md" }
]
checks = [{ command = "Not run: waits for E84-T01 to T03 and E85-T01 to T04", by = "local" }]
captured = []
```

## Summary

**Role** reviewer. **Target** the orchestration review. **Depends on** E84-T01 to T03 and E85-T01 to T04.

## Tasks

1. Check the contract, claim register and each ticket's evidence at its pinned commit.
2. Re-run Epic 85's scenarios across the registry and record every exclusion.
3. Assert the closure facts only after the checks support them.

## Acceptance criteria

- [ ] RULE-84-99. The review checks the registry, routing and rehydration against Epic 85's scenarios, with every exclusion recorded.

## Verification

```sh
HENCE_AGENT=reviewer hence task complete finalise development/epics/epic-84-model-orchestration/epic-84-model-orchestration.spl --agent reviewer
```

## Result

Not started.
