# E40-T08 · Record snapshot D's missing entry

## Summary

**Role** engineer. **Target** a scoped missing entry for the design-system result of snapshot D in the spike and its expected output. **Depends on** [E40-T06](E40-T06-linked-replay.md).

## Tasks

1. Where snapshot D gives no design-system conclusion, record a missing entry naming the declared inventory and the read sequence it was checked at, as RULE-40-04 asks.
2. Keep the conclusion's status unknown: the missing entry is scoped to that inventory and sequence and never becomes a negative fact.
3. Add the case to the spike's checks: the entry is present, scoped, and gone once a later snapshot supplies the pattern's checked state.

## Acceptance criteria

- [ ] RULE-40-04. Snapshot D records a missing entry naming the declared inventory and read sequence, and its status stays unknown.
- [ ] RULE-40-04. A later snapshot with the pattern's checked state drops the entry and gives the result.

## Verification

From the repository root:

```sh
python3 -B tools/spike_epic40_query.py
python3 -I development/tools/plan_walk.py --strict development/epics/epic-40-*/*.spl
```

Then, after a CI run on GitHub passes, pin at its commit and cite it. `HENCE_AGENT=engineer hence task complete missing-entry development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl --agent engineer`.

## Notes

[finding 06](../findings/06-handoff-readiness.md), "To close Epic 40", step 3. Absence is never falsity (design 4 and the subject walk contract's statuses): the entry says what was looked at, not that the pattern lacks a state.

Cite CI's `vectors` job, which runs the spike once [E40-T07](E40-T07-profile-data.md) adds it.

## Result

Not started.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:missing-entry"
context = "epic-40"
goal = "Snapshot D's missing design-system result is a scoped missing entry, and its status stays unknown."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-40-04"
says = "Snapshot D records a scoped missing entry and its status stays unknown."
artifacts = [{ path = "docs/contracts/subject-walk.md" }]
checks = []
captured = []
```
