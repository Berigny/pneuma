# E26-T02 · Capture Desktop sessions if their test passed

## Summary

**Role** engineer. **Target** Desktop sessions on the computer captured through the same plugin and the ingester, if their test passed. **Depends on** [E23-T99](../../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E19-T99](../../epic-19-client-tests/tickets/E19-T99-finalise.md); inside this plan it is a root task (`no-deps-desktop-sessions`).

## Tasks

1. Check E19-T05's entry for Desktop sessions.
2. If chosen, deliver Desktop sessions through the plugin to the ingester, as E19-T02 tested.
3. Report a cloud-run chat as not captured.
4. Run a scripted synthetic Desktop session end to end on the Mac.
5. If E19-T05 does not choose this path, record it in the Result as not shipped, citing the test's outcome, and complete the task with that Result.

## Acceptance criteria

- [ ] RULE-26-01. Shipped only on a recorded pass.
- [ ] RULE-26-01. A cloud-run chat is reported as not captured.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-app
```

Record the Desktop version and the outcome. Then `HENCE_AGENT=engineer hence task complete desktop-sessions development/epics/epic-26-capture-paths/epic-26-capture-paths.spl --agent engineer`.

## Notes

[Copy per client](../../../../docs/design.md#copy-per-client): Desktop sessions on the computer, first slice, if its spike passes. The test is [E19-T02](../../epic-19-client-tests/tickets/E19-T02-desktop-sessions-and-files.md)'s.

## Result

Pending. Ticket verification not run.
