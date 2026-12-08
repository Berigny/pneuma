# E20-T04 · Propose the idle-pass settings

## Summary

**Role** engineer. **Target** a proposal for each idle-pass setting of design 12 item 9, citing the Mac measures, put to the owner. **Depends on** [E20-T01](E20-T01-flush-cost.md), [E20-T02](E20-T02-mac-timings.md) and [E20-T03](E20-T03-idle-pass-spike.md).

## Tasks

1. Propose the idle time and the daily run, starting from 15 idle minutes and a daily time the person picks.
2. Propose the batch size, the time budget and the write cap from the measures of E20-T03.
3. Propose the daily fallback and the turn-close idle timeout for hook turns.
4. Cite the measure each value rests on, from E20-T01 to E20-T03.
5. Put the proposal to the owner and record the decision in `docs/decisions.md`. The reviewer then asserts `idle-settings-approved`.

## Acceptance criteria

- [ ] RULE-20-04. The proposal cites each measure it rests on.
- [ ] RULE-20-04. Each of the seven settings has a proposed value.
- [ ] RULE-20-04. The owner's decision is in `docs/decisions.md` before `idle-settings-approved` is asserted.

## Verification

On the owner's Mac, from the repository root, once the owner's entry is in `docs/decisions.md`:

```sh
P=development/epics/epic-20-mac-timings-and-idle/epic-20-mac-timings-and-idle.spl
git log -1 --format=%H -- docs/decisions.md
hence task assert '(given idle-settings-approved)' "$P" --agent reviewer --task idle-settings
HENCE_AGENT=engineer hence task complete idle-settings "$P" --agent engineer
```

Record the commit of the entry in the Result.

## Notes

Item 9 in [design 12](../../../../docs/design.md#still-to-decide) lists the settings. [Finding 02](../findings/02-idle-settings.md) shows where each stands.

Scheduling by OS idle time and the daily fallback are built in [E23-T03](../../epic-23-app-and-ingester/tickets/E23-T03-idle-scheduling.md), with these settings as budgets.

A setting changes no rule and no event; it decides only where a run stops (F10.1).

## Result

Pending. Ticket verification not run.
