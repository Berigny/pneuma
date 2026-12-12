# E40-T07 · Make the kind profiles versioned data

## Summary

**Role** engineer. **Target** the three kind profiles as versioned data files that the spike's run reads, in place of the Markdown of [finding 03](../findings/03-kind-profiles.md). **Depends on** [E40-T06](E40-T06-linked-replay.md).

## Tasks

1. Write each kind's profile (scope, eight node questions, O requirements, X defaults and exceptions, and the external terms it uses) as a versioned data file under the epic's `fixtures/`, with its version and hash.
2. Make `tools/spike_epic40_query.py` read the profiles from those files, and record each profile's id and hash in every snapshot it writes.
3. Pin any external term a profile uses, or state that none affects a conclusion, as the mapping register does.
4. Run the spike in CI's `vectors` job, so that this epic's claims can cite a CI capture.
5. Show that a changed profile is a new version: a snapshot replayed under the old profile gives its old result, and under the new one says which profile it used.

## Acceptance criteria

- [ ] RULE-40-02. Each kind's profile is versioned data that a run reads, and every snapshot names the profile id and hash it used.
- [ ] RULE-40-06. A snapshot replays under the profile version it recorded.
- [ ] RULE-40-06. CI's `vectors` job runs the spike, and it passes.

## Verification

From the repository root:

```sh
python3 -B tools/spike_epic40_query.py
python3 -I development/tools/plan_walk.py --strict development/epics/epic-40-*/*.spl
```

Then, after a CI run on GitHub passes, pin at its commit and cite it. `HENCE_AGENT=engineer hence task complete profile-data development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl --agent engineer`.

## Notes

[finding 06](../findings/06-handoff-readiness.md), "To close Epic 40", step 2: RULE-40-02 holds only in part while the profiles are Markdown. This does not wait for Epic 34; the spike's reference engine reads the data. The spike runs its checks and prints its results; it has no CI step yet, so this ticket adds one, and E40-T08 and E40-T09 cite it.

## Result

Not started.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:profile-data"
context = "epic-40"
goal = "Each kind's profile is versioned data a run reads, named by id and hash in every snapshot."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-40-02"
says = "Each kind's profile is versioned data that a run reads."
artifacts = [{ path = "docs/contracts/subject-walk.md" }]
checks = []
captured = []

[[claim]]
id = "rule-40-06"
says = "A snapshot replays under the profile version it recorded."
artifacts = []
checks = []
captured = []
```
