# E93-T06 · Cited memory across workers

## Record

```record
trace = "ticket-walk/0"
subject = "task:cited-release"
context = "epic-93"
goal = "Use the same scoped selection and source references across local clients and permitted worker changes, with drift, revocation and no replay controls."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-93-06"
says = "Use the same scoped selection and source references across local clients and permitted worker changes, with drift, revocation and no replay controls."
artifacts = [
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "spikes/local-http-api/src/verified_use.rs" },
  { path = "spikes/local-http-api/node/test/verifiedUse.test.js" },
  { path = "spikes/local-http-api/node/test/offlineSearch.test.js" },
  { path = "spikes/local-http-api/src/applicability.rs" },
  { path = "spikes/local-http-api/node/src/autoRouting.js" },
  { path = "spikes/local-http-api/node/src/providers/combo.js" },
  { path = "spikes/local-http-api/node/test/projectSwitch.test.js" },
  { path = "spikes/local-http-api/node/test/combo.test.js" },
  { path = "spikes/local-http-api/node/test/chatSession.test.js" },
  { path = "spikes/local-http-api/node/src/chatSession.js" },
  { path = "spikes/local-http-api/node/src/projectHost.js" },
  { path = "spikes/local-http-api/node/src/projectSwitch.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "development/epics/epic-93-shared-retrieval/epic-93.contract.yaml" },
  { path = "development/epics/epic-93-shared-retrieval/findings/SYNTHESIS.md" }
]
checks = [
  { command = "npm test --prefix spikes/local-http-api/node", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. Origin in the [owner decision](../../../../docs/decisions.md#foundation-first). See the [scope and controls](../findings/SYNTHESIS.md).

## Tasks

Use the same scoped selection and source references across local clients and permitted worker changes, with drift, revocation and no replay controls. Preserve the E92 comparison, the sealed data boundary and current release rules.

## Acceptance criteria

- [ ] RULE-93-06. Use the same scoped selection and source references across local clients and permitted worker changes, with drift, revocation and no replay controls.

## Verification

Change the vault position while retaining the same next-turn number. Check for zero dispatches. Change or replace the reservation and repeat with a local fallback, ensuring no stale context reaches the next worker.

Exercise the normal case and withdrawal, missing authority or stale evidence. Keep the demonstration separate from passing CI evidence at the reviewed revision.

## Result

Awaiting independent evidence.
