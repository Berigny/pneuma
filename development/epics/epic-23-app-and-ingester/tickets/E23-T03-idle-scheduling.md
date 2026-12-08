# E23-T03 · Schedule the idle pass by OS idle time

## Summary

**Role** engineer. **Target** scheduling of the idle pass in the app: by OS idle time, daily at the person's chosen time, and the daily fallback, with the owner's settings as budgets. **Depends on** [E23-T01](E23-T01-app-binary.md) and [E20-T99](../../epic-20-mac-timings-and-idle/tickets/E20-T99-finalise.md).

## Tasks

1. Set the app's defaults to the owner's settings in `docs/decisions.md` (E20-T04): idle time, daily run, batch size, time budget, write cap, daily fallback and turn-close idle timeout.
2. Start the idle pass after the recorded idle time, using macOS idle time.
3. Run it daily at the time the person picks, within the budgets.
4. Run the daily fallback between captures when steady capture keeps the Mac from going idle.
5. Test each trigger with a scripted clock and synthetic captures.

## Acceptance criteria

- [ ] RULE-23-04. Scheduling uses the owner's recorded settings.
- [ ] RULE-23-04. A run stops at its time budget or write cap and resumes later with the same events as one run.
- [ ] RULE-23-04. Under a capture every second the daily fallback still finishes a run.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-app
cargo test --locked -p pneuma-idle
```

Then `HENCE_AGENT=engineer hence task complete idle-scheduling development/epics/epic-23-app-and-ingester/epic-23-app-and-ingester.spl --agent engineer`.

## Notes

Item 9 in [design 12](../../../../docs/design.md#still-to-decide), and the scheduling row of [foundation 11](../../../../docs/foundation.md#11-deferred).

The settings and the measures behind them are Epic 20's ([E20-T04](../../epic-20-mac-timings-and-idle/tickets/E20-T04-idle-settings.md)). The pass and its resume are F10.1's ([E16-T01](../../epic-16-idle-pass-and-verifier/tickets/E16-T01-idle-pass.md)).

A setting decides only where a run stops, never what an event says.

## Result

Pending. Ticket verification not run.
