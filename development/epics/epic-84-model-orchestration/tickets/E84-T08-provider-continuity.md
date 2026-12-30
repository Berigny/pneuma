# E84-T08 · Private rebuild and provider continuity

## Record

```record
trace = "ticket-walk/0"
subject = "task:provider-continuity"
context = "epic-84"
goal = "Owner request for live independent evidence, private provider use and switching when a choice is unavailable. Replace detected personal data before provider calls, restore only matching values locally and switch unavailable automatic workers within the same evidence, budget and disclosure constraints."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-84-08"
says = "Replace detected personal data before provider calls, restore only matching values locally and switch unavailable automatic workers within the same evidence, budget and disclosure constraints."
artifacts = [
  { path = "spikes/local-http-api/node/src/pii.js" },
  { path = "spikes/local-http-api/node/src/redactingProvider.js" },
  { path = "spikes/local-http-api/node/src/providers/openaiApi.js" },
  { path = "spikes/local-http-api/node/src/providerRegistry.js" },
  { path = "spikes/local-http-api/node/src/customProviders.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/src/autoRouting.js" },
  { path = "spikes/local-http-api/node/src/persistentAssistant.js" },
  { path = "spikes/local-http-api/node/src/inferencePolicy.js" },
  { path = "spikes/local-http-api/node/test/autoRouting.test.js" },
  { path = "spikes/local-http-api/node/test/pii.test.js" },
  { path = "spikes/local-http-api/node/test/inferencePolicy.test.js" },
  { path = "spikes/local-http-api/node/test/providerForm.test.js" },
  { path = "spikes/local-http-api/node/test/persistentAssistant.test.js" },
  { path = "spikes/local-http-api/public/app.js" },
  { path = "spikes/local-http-api/public/index.html" },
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

1. Replace detected personal data before provider calls, restore only matching values locally and switch unavailable automatic workers within the same evidence, budget and disclosure constraints.
2. Demonstrate refusal on stale authority, compare fresh and changed evidence, test failure handling and document remaining limits.

## Acceptance criteria

- [ ] RULE-84-08. Replace detected personal data before provider calls, restore only matching values locally and switch unavailable automatic workers within the same evidence, budget and disclosure constraints.

## Verification

Run the local Node suite with the Rust trial bridge. Keep synthetic live observations separate from CI captures and production evidence.

## Result

The controlled HTTP endpoints simulated a missing model, unavailable service, changed tariff and failed submission. Only an independently eligible worker received the prompt. A replacement needed its own source grant. Ambiguous delivery stopped the turn and kept the reservation. The next turn skipped that deployment until its 60-second cooldown elapsed.

A narrow browser check saved and reloaded the contact preference. Existing settings kept it off. The wire check saw masked contact tokens with explicit permission, and the local reply contained both originals. Protected terms, secrets and private prompts stayed local. Prior-call tokens stayed masked, including across retries. Detection is limited to recognised patterns and registered terms. This trial uses synthetic inputs and simulated services. CI evidence remains open.
