# E92-T10 · Owner and assistant review

## Record

```record
trace = "ticket-walk/0"
subject = "task:project-inspection"
context = "epic-92"
goal = "Owner and assistant review for a synthetic project handoff."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-92-10"
says = "An owner can inspect a bounded current snapshot and grant one client one selected release which stops on changed evidence or worktree."
artifacts = [
  { path = "development/epics/epic-92-project-handoff/findings/06-current-checks-and-cost.md" },
  { path = "spikes/local-http-api/node/src/projectChecks.js" },
  { path = "spikes/local-http-api/node/test/projectChecks.test.js" },
  { path = "spikes/local-http-api/node/src/projectHost.js" },
  { path = "spikes/local-http-api/node/src/projectProposal.js" },
  { path = "spikes/local-http-api/node/src/checkoutReview.js" },
  { path = "spikes/local-http-api/node/test/checkoutReview.test.js" },
  { path = "spikes/local-http-api/node/project.mjs" },
  { path = "spikes/local-http-api/node/dev.mjs" },
  { path = "spikes/local-http-api/project-mcp.md" },
  { path = "development/epics/epic-92-project-handoff/findings/05-repository-aware-restart.md" },
  { path = "development/epics/epic-92-project-handoff/epic-92.contract.yaml" },
  { path = "development/epics/epic-92-project-handoff/findings/SYNTHESIS.md" }
]
checks = [
  { command = "node --test spikes/local-http-api/node/test/projectChecks.test.js", by = "local" },
  { command = "npm.cmd test --prefix spikes/local-http-api/node", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. Independent fixture against the handoff contract. Origin in the [owner decision](../../../../docs/decisions.md#repository-aware-handoff).

## Tasks

An owner can inspect a bounded current snapshot and grant one client one selected release which stops on changed evidence or worktree. Verify the boundary with both positive and negative cases. Preserve the original statement, source revision and custody rules.

## Acceptance criteria

- [ ] RULE-92-10. An owner can inspect a bounded current snapshot and grant one client one selected release which stops on changed evidence or worktree.

## Verification

Run the named synthetic cases and recheck the combined demonstration before review. Keep manual checks separate from CI.

## Result

See the [local comparison](../findings/05-repository-aware-restart.md). Independent review and exact revision CI are pending.

[Follow-up observations and remaining checks](../findings/06-current-checks-and-cost.md) are local only.
