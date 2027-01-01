# E92-T08 · Changes since handoff

## Record

```record
trace = "ticket-walk/0"
subject = "task:linked-changes"
context = "epic-92"
goal = "Changes since handoff for a synthetic project handoff."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-92-08"
says = "Compare explicitly linked tracked inputs at their source and current revisions and distinguish subsequent working changes, restoration and unavailable evidence."
artifacts = [
  { path = "development/epics/epic-92-project-handoff/findings/06-current-checks-and-cost.md" },
  { path = "spikes/local-http-api/node/bench/checkoutLatency.mjs" },
  { path = "spikes/local-http-api/node/src/linkedChanges.js" },
  { path = "spikes/local-http-api/node/test/linkedChanges.test.js" },
  { path = "spikes/local-http-api/node/src/checkoutReview.js" },
  { path = "development/epics/epic-92-project-handoff/findings/05-repository-aware-restart.md" },
  { path = "development/epics/epic-92-project-handoff/epic-92.contract.yaml" },
  { path = "development/epics/epic-92-project-handoff/findings/SYNTHESIS.md" }
]
checks = [
  { command = "node spikes/local-http-api/node/bench/checkoutLatency.mjs", by = "local" },
  { command = "npm.cmd test --prefix spikes/local-http-api/node", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. Independent fixture against the handoff contract. Origin in the [owner decision](../../../../docs/decisions.md#repository-aware-handoff).

## Tasks

Compare explicitly linked tracked inputs at their source and current revisions and distinguish subsequent working changes, restoration and unavailable evidence. Verify the boundary with both positive and negative cases. Preserve the original statement, source revision and custody rules.

## Acceptance criteria

- [ ] RULE-92-08. Compare explicitly linked tracked inputs at their source and current revisions and distinguish subsequent working changes, restoration and unavailable evidence.

## Verification

Run the named synthetic cases and recheck the combined demonstration before review. Keep manual checks separate from CI.

## Result

See the [local comparison](../findings/05-repository-aware-restart.md). Independent review and exact revision CI are pending.

[Follow-up observations and remaining checks](../findings/06-current-checks-and-cost.md) are local only.
