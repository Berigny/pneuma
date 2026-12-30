# E84-T07 · Independent live task evaluations

## Record

```record
trace = "ticket-walk/0"
subject = "task:live-evaluations"
context = "epic-84"
goal = "Owner request for live independent evidence, private provider use and switching when a choice is unavailable. Check independently signed task results against fresh synthetic cases, deployment, baseline and expiry before allowing selection. Preserve failures and keep sponsor admission separate."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-84-07"
says = "Check independently signed task results against fresh synthetic cases, deployment, baseline and expiry before allowing selection. Preserve failures and keep sponsor admission separate."
artifacts = [
  { path = "spikes/local-http-api/node/src/liveEvaluation.js" },
  { path = "spikes/local-http-api/node/src/autoRouting.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/src/providers/openaiApi.js" },
  { path = "spikes/local-http-api/node/test/liveEvaluation.test.js" },
  { path = "spikes/local-http-api/node/test/autoRouting.test.js" },
  { path = "spikes/local-http-api/node/src/inferencePolicy.js" },
  { path = "spikes/local-http-api/README.md" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. Independent local trial using the E84 interfaces. See [the decision](../../../../docs/decisions.md#live-worker-evidence-and-switching), design sections 9 and 13, and E87's source constraints. No production rollout or paid service is required.

## Tasks

1. Check independently signed task results against fresh synthetic cases, deployment, baseline and expiry before allowing selection. Preserve failures and keep sponsor admission separate.
2. Demonstrate refusal on stale authority, compare fresh and changed evidence, test failure handling and document remaining limits.

## Acceptance criteria

- [ ] RULE-84-07. Check independently signed task results against fresh synthetic cases, deployment, baseline and expiry before allowing selection. Preserve failures and keep sponsor admission separate.

## Verification

Run the local Node suite with the Rust trial bridge. Keep synthetic live observations separate from CI captures and production evidence.

## Result

Awaiting checks.
