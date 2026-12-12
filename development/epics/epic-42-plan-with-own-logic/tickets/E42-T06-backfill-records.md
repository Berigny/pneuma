# E42-T06 · Record every completed ticket

## Summary

**Role** engineer. **Target** a pinned record in every ticket whose task Hence has completed. **Depends on** [E42-T08](E42-T08-baseline-built-code.md).

[Finding 01](../findings/01-self-application.md) and [finding 02](../findings/02-forward-plan.md).

## Tasks

1. List the completed tasks across all plans.
2. Write a record for each, claims taken from its acceptance criteria and artifacts from its Result. Where a Result names no artifact, record the claim unpinned, so that its status is unknown, rather than guessing.
3. Pin each record and run `plan_walk --strict`.

## Acceptance criteria

- [ ] Every completed task has a record, and `plan_walk --strict` reports no revisit and no unrecorded notice.
- [ ] Each claim that cannot be pinned is listed in the Result with its ticket.

## Verification

```sh
python3 -I development/tools/plan_walk.py --strict development/epics/*/*.spl
HENCE_AGENT=engineer hence task complete backfill-records development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent engineer
```

## Result

Not started.
