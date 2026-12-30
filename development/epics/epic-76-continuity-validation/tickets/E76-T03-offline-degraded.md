# E76-T03 · Offline recall and degraded mode

## Record

```record
trace = "ticket-walk/0"
subject = "task:offline-degraded"
context = "epic-76"
goal = "Owner direction of 2026-12-30. With no network, recall and explanation work without generation, and the degraded mode is labelled with E71's local-generation limit recorded."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-76-03"
says = "With no network, recall and explanation work without generation; the degraded mode is labelled, and the local-generation limit from E71 is recorded."
artifacts = [
  { path = "spikes/local-http-api/node/acceptance-macos.mjs" },
  { path = "development/epics/epic-71-early-selection/findings/07-measurements.md" }
]
checks = [{ command = "cd spikes/local-http-api/node && npm run acceptance:macos", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** the offline degraded mode. **Depends on** none.

## Tasks

1. With all external providers disabled, prove recall and explanation still answer from the vault with no network.
2. Label the degraded mode in the UI: generation needs a provider, recall does not.
3. Record E71's finding that the local model reproduced only four of 17 cleared answers as the local-generation limit, and never present degraded mode as parity.

## Acceptance criteria

- [ ] RULE-76-03. With no network, recall and explanation work without generation; the degraded mode is labelled, and the local-generation limit from E71 is recorded.

## Verification

```sh
HENCE_AGENT=engineer hence task complete offline-degraded development/epics/epic-76-continuity-validation/epic-76-continuity-validation.spl --agent engineer
```

## Result

Not started. The macOS acceptance script already aborts any non-loopback request and proves the offline mock path; the recall-only degraded UI is open.
