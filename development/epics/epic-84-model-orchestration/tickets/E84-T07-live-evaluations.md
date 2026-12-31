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
checks = [
  { command = "node --test --test-concurrency=3 spikes/local-http-api/node/test/*.test.js", by = "local" }
]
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

Two local CPU runs used one temporary worker, fresh challenges and seven tasks. Both scored 17/42 exact replies. Across the two runs it answered 8/56 supported questions correctly, returned HOLD unnecessarily 39 times and withheld 26/28 unsupported answers. No task passed all six probes in either run. Observed p95 was 265 ms across the 84 short responses excluding setup. The model file SHA-256 was `74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db`. The forms repeat and the writing tests use single words. These results cannot establish general capability.

Two preliminary exact-copy controls failed on punctuation and brackets. The diagnostic used a synthetic transport-only admission and separate temporary signing keys. It created no deployment authority. Separate local scripts verified the signatures and reconstructed expected outcomes from the seeds. A controlled API fixture also exercised a passing signed record, a missing record, revocation before dispatch and cost limits. The real worker remained ineligible. No paid or hosted evaluation ran.

Keep production selection off pending independent deployment review and CI. The synthetic runtime check uses both selective chat and early selection in the same workflow run. It does not run a live worker.
