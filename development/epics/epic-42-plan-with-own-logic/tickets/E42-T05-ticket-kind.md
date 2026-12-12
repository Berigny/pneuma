# E42-T05 · Open a ticket kind through the kind process

## Summary

**Role** engineer. **Target** `kind:ticket/0` opened through Epic 34's kind process, with an eight-node profile for development tickets. **Depends on** [E42-T02](E42-T02-ticket-records.md) and `epic-34-handoff-accepted`.

[Finding 01](../findings/01-self-application.md) and [finding 02](../findings/02-forward-plan.md).

## Tasks

1. Open the ticket kind under an open category of the project's own records, through E34-T01's kind process.
2. Write its profile: the O and X questions at each node as in the [ticket records contract](../../../ticket-records.md) §2, defaults and exceptions.
3. Replace the trace's placeholder kind with the resolved kind address, and run the records through Epic 34's subject walk instead of `plan_walk`'s local rules.

## Acceptance criteria

- [ ] Every record resolves to an opened kind, and Epic 34's subject walk derives the same statuses as `plan_walk`.

## Verification

```sh
python3 -I development/tools/plan_walk.py --strict development/epics/*/*.spl
HENCE_AGENT=engineer hence task complete ticket-kind development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent engineer
```

## Result

Not started.
