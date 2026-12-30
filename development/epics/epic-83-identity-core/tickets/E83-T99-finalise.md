# E83-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-83"
goal = "Review the identity core against Epic 85's continuity scenarios and record every exclusion."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-83-99"
says = "The review checks the signed identity records, anchors and restore paths against Epic 85's scenarios, with every exclusion recorded."
artifacts = [
  { path = "development/epics/epic-83-identity-core/epic-83.contract.yaml" },
  { path = "development/epics/epic-83-identity-core/findings/SYNTHESIS.md" }
]
checks = [{ command = "Not run: waits for E83-T01 to T03 and E85-T01 to T04", by = "local" }]
captured = []
```

## Summary

**Role** reviewer. **Target** the identity-core review that hands to Epic 84, Epic 85 and Epic 29. **Depends on** E83-T01 to T03 and E85-T01 to T04.

## Tasks

1. Check the contract, claim register and each ticket's evidence at its pinned commit.
2. Re-run Epic 85's continuity scenarios against the identity core and record every exclusion.
3. Assert the closure facts only after the checks support them.

## Acceptance criteria

- [ ] RULE-83-99. The review checks the signed identity records, anchors and restore paths against Epic 85's scenarios, with every exclusion recorded.

## Verification

```sh
HENCE_AGENT=reviewer hence task complete finalise development/epics/epic-83-identity-core/epic-83-identity-core.spl --agent reviewer
```

## Result

Not started.
