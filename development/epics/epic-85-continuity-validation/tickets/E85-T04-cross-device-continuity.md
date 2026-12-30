# E85-T04 · Cross-device identity continuity

## Record

```record
trace = "ticket-walk/0"
subject = "task:cross-device-continuity"
context = "epic-85"
goal = "Owner direction of 2026-12-30. A restore or sealed exchange to another device reopens the same instance UUID and anchors and passes the continuity scenario."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-85-04"
says = "A restore or sealed exchange to another device reopens the same instance UUID and anchors, and the continuity scenario passes there."
artifacts = [
  { path = "spikes/local-http-api/tests/capture_bridge.rs" },
  { path = "development/epics/epic-53-durable-across-years/README.md" }
]
checks = [{ command = "Not run: waits for E83-T01 and E83-T03", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** continuity after device migration. **Depends on** E83-T01 and E83-T03.

## Tasks

1. Restore the identity core onto a second device from the recovery key alone and from E53's sealed exchange.
2. Assert the instance UUID and every surviving anchor match, and withdrawn or erased anchors stay gone.
3. Re-run the model-swap scenario on the restored device and record every exclusion.

## Acceptance criteria

- [ ] RULE-85-04. A restore or sealed exchange to another device reopens the same instance UUID and anchors, and the continuity scenario passes there.

## Verification

```sh
HENCE_AGENT=engineer hence task complete cross-device-continuity development/epics/epic-85-continuity-validation/epic-85-continuity-validation.spl --agent engineer
```

## Result

Not started.
