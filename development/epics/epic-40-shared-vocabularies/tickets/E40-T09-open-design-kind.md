# E40-T09 · Open the design-system kind through the kind process

## Summary

**Role** engineer. **Target** the design-system kind opened through Epic 34's kind process, in place of the placeholder `kind:design-system/0`. **Depends on** [E40-T06](E40-T06-linked-replay.md) and the reviewer's `epic-34-built-approved`, recorded once E34-T01 (kinds) and E34-T04 to E34-T06 (the subject walk) are built and accepted.

## Tasks

1. Open the design-system kind through the kind process of [E34-T01](../../epic-34-kinds/tickets/E34-T01-kinds-dictionaries.md), and replace the placeholder address in the spike and its snapshots with the opened kind's.
2. Reuse the same entities, and report the pattern's checked state separately from the API's.
3. Replay every earlier snapshot: each gives the result it recorded, under its recorded profile and kind.

## Acceptance criteria

- [ ] RULE-40-05. The design-system kind is opened through the kind process, reuses the same entities and reports its pattern's checked state separately from the API's.
- [ ] RULE-40-06. Every earlier snapshot replays to its recorded result.

## Verification

From the repository root:

```sh
python3 -B tools/spike_epic40_query.py
python3 -I development/tools/plan_walk.py --strict development/epics/epic-40-*/*.spl
```

Then, after a CI run on GitHub passes, pin at its commit and cite it. `HENCE_AGENT=engineer hence task complete open-design-kind development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl --agent engineer`.

## Notes

[finding 06](../findings/06-handoff-readiness.md), "To close Epic 40", step 1: RULE-40-05 is not met while the kind is a placeholder. The plan's `epic-34-handoff-accepted` was recorded early, for the design handoff of E40-T02 ([finding 06](../findings/06-handoff-readiness.md), "Entry"), so this ticket waits on a separate fact, `epic-34-built-approved`, which a reviewer records only after E34-T99 is accepted with E34-T01 and E34-T04 to E34-T06 built.

Cite CI's `vectors` job, which runs the spike once [E40-T07](E40-T07-profile-data.md) adds it.

## Result

Not started.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:open-design-kind"
context = "epic-40"
goal = "The design-system kind is opened through the kind process and every earlier snapshot still replays."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-40-05"
says = "The design-system kind is opened through the kind process and reuses the same entities."
artifacts = [{ path = "docs/contracts/subject-walk.md" }]
checks = []
captured = []

[[claim]]
id = "rule-40-06"
says = "Every earlier snapshot replays to its recorded result."
artifacts = []
checks = []
captured = []
```
