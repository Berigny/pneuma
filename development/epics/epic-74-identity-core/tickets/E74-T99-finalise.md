# E74-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-74"
goal = "Review the identity core against Epic 76's continuity scenarios and record every exclusion."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-74-99"
says = "The review checks the signed identity records, anchors and restore paths against Epic 76's scenarios, with every exclusion recorded."
artifacts = [
  { path = "development/epics/epic-74-identity-core/epic-74.contract.yaml" },
  { path = "development/epics/epic-74-identity-core/findings/SYNTHESIS.md" }
]
checks = [{ command = "Not run: waits for E74-T01 to T03 and E76-T01 to T04", by = "local" }]
captured = []
```

## Summary

**Role** reviewer. **Target** the identity-core review that hands to Epic 75, Epic 76 and Epic 29. **Depends on** E74-T01 to T03 and E76-T01 to T04.

## Tasks

1. Check the contract, claim register and each ticket's evidence at its pinned commit.
2. Re-run Epic 76's continuity scenarios against the identity core and record every exclusion.
3. Assert the closure facts only after the checks support them.

## Acceptance criteria

- [ ] RULE-74-99. The review checks the signed identity records, anchors and restore paths against Epic 76's scenarios, with every exclusion recorded.

## Verification

```sh
HENCE_AGENT=reviewer hence task complete finalise development/epics/epic-74-identity-core/epic-74-identity-core.spl --agent reviewer
```

## Result

Not started.
