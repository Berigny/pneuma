# E93-T07 · Application comparisons

## Record

```record
trace = "ticket-walk/0"
subject = "task:application-controls"
context = "epic-93"
goal = "Compare the fixed coding pilot and prior recall with the shared application reader on the original 200 rare questions and 50000 records. Report timing scope and exclusions."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-93-07"
says = "Compare the fixed coding pilot and prior recall with the shared application reader on the original 200 rare questions and 50000 records. Report timing scope and exclusions."
artifacts = [
  { path = "spikes/local-http-api/src/foundation/probes.rs" },
  { path = "spikes/local-http-api/foundation_panel.py" },
  { path = "spikes/local-http-api/node/bench/projectLatency.mjs" },
  { path = "spikes/local-http-api/README.md" },
  { path = "spikes/local-http-api/src/foundation.rs" },
  { path = "development/epics/epic-93-shared-retrieval/epic-93.contract.yaml" },
  { path = "development/epics/epic-93-shared-retrieval/findings/SYNTHESIS.md" }
]
checks = [
  { command = "python -I -B spikes/local-http-api/foundation_panel.py ORIGINAL_DIRECTORY", by = "local" },
  { command = "node spikes/local-http-api/node/bench/projectLatency.mjs", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. Origin in the [owner decision](../../../../docs/decisions.md#foundation-first). See the [scope and controls](../findings/SYNTHESIS.md).

## Tasks

Compare the fixed coding pilot and prior recall with the shared application reader on the original 200 rare questions and 50000 records. Report timing scope and exclusions. Preserve the E92 comparison, the sealed data boundary and current release rules.

## Acceptance criteria

- [ ] RULE-93-07. Compare the fixed coding pilot and prior recall with the shared application reader on the original 200 rare questions and 50000 records. Report timing scope and exclusions.

## Verification

Exercise the normal case and withdrawal, missing authority or stale evidence. Keep the demonstration separate from passing CI evidence at the reviewed revision.

## Result

Awaiting independent evidence.
