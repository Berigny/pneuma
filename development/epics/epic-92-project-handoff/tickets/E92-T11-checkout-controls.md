# E92-T11 · Independent changing-repository comparison

## Record

```record
trace = "ticket-walk/0"
subject = "task:checkout-controls"
context = "epic-92"
goal = "Independent changing-repository comparison for a synthetic project handoff."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-92-11"
says = "Compare changing repositories across sessions with equally maintained Markdown and report action, effort, safety and uncertainty separately."
artifacts = [
  { path = "development/epics/epic-92-project-handoff/findings/06-current-checks-and-cost.md" },
  { path = "spikes/local-http-api/node/bench/checkoutControls.mjs" },
  { path = "spikes/local-http-api/node/test/checkoutControls.test.js" },
  { path = "spikes/local-http-api/node/test/checkoutReview.test.js" },
  { path = "development/epics/epic-92-project-handoff/findings/05-repository-aware-restart.md" },
  { path = "development/epics/epic-92-project-handoff/epic-92.contract.yaml" },
  { path = "development/epics/epic-92-project-handoff/findings/SYNTHESIS.md" }
]
checks = [
  { command = "node spikes/local-http-api/node/bench/checkoutControls.mjs", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. Independent fixture against the handoff contract. Origin in the [owner decision](../../../../docs/decisions.md#repository-aware-handoff).

## Tasks

Compare changing repositories across sessions with equally maintained Markdown and report action, effort, safety and uncertainty separately. Verify the boundary with both positive and negative cases. Preserve the original statement, source revision and custody rules.

## Acceptance criteria

- [ ] RULE-92-11. Compare changing repositories across sessions with equally maintained Markdown and report action, effort, safety and uncertainty separately.

## Verification

Run the named synthetic cases and recheck the combined demonstration before review. Keep manual checks separate from CI.

## Result

See the [local comparison](../findings/05-repository-aware-restart.md). Independent review and exact revision CI are pending.

[Follow-up observations and remaining checks](../findings/06-current-checks-and-cost.md) are local only.
