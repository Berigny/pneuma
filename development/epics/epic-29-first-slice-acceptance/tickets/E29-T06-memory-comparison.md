# E29-T06 · Compare with built-in memory on scripted tasks

## Summary

**Role** engineer. **Target** a comparison of pneuma with a client's built-in memory and with a plain Markdown memory server, on scripted synthetic tasks, judged against a criterion committed before the run. **Depends on** the same handoffs as [E29-T01](E29-T01-mvp-suite-on-app.md); inside this plan it is a root task (`no-deps-memory-comparison`).

## Tasks

1. Write the criterion before any run and commit it. The criterion is that pneuma beats the plain server on two things:
   - recall of a superseded decision's replacement;
   - keeping an erased item gone.

   It may cost at most a stated number of extra tokens and steps a task. The owner approves the numbers.
2. Write at least 12 scripted tasks in throwaway projects. Each plants decisions over several sessions, supersedes one, erases one, and then asks for the current decision, the superseded one's fate and the erased item.
3. Run each task three ways on the same client:
   - with pneuma;
   - with the client's built-in memory and project instructions;
   - with a plain Markdown memory server.

   Keep every transcript in a folder outside the repository.
4. Score each run in plain code from the transcript:
   - the right current decision named;
   - the superseded decision not offered as current;
   - the erased item absent;
   - the tokens and tool steps used.
5. Record the per-task table and the result against the criterion in the Result. If pneuma does not meet it, record the owner's review of the first slice's scope in `docs/decisions.md` before phase 2 starts.

## Acceptance criteria

- [ ] RULE-29-05. The criterion is committed before the first run, and the result is judged against it.
- [ ] RULE-29-02. Every task is a scripted synthetic chat in a throwaway project, and only scores, counts and the criterion are committed.
- [ ] RULE-29-05. A result that misses the criterion has the owner's recorded review of scope.

## Verification

Record the revision of the criterion, each run's client and version, and the scoring script's output in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete memory-comparison development/epics/epic-29-first-slice-acceptance/epic-29-first-slice-acceptance.spl --agent engineer
```

## Notes

Design 10, "Worth its weight", accepted from [proposed growth](../../../../docs/proposed-growth.md), section 3, on 2026-12-13. The design argued pneuma's guarantees but set no test of their daily value against what clients already ship, and no point at which the plan would change. This ticket supplies both.

The tasks test what pneuma claims to do better: supersession, erasure and checked recall. They do not test general helpfulness. [AGENTS.md](../../../../AGENTS.md#data) allows only synthetic data.

## Result

Not started.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:memory-comparison"
context = "epic-29"
goal = "pneuma's daily value is measured against built-in memory and a plain server, on a criterion fixed before the run."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-29-05-criterion"
says = "The criterion is committed before the first run, and the result is judged against it."
artifacts = [{ path = "docs/design.md", section = "MVP checks" }]
checks = []
captured = []

[[claim]]
id = "rule-29-02-synthetic"
says = "Every task is a scripted synthetic chat in a throwaway project; only scores, counts and the criterion are committed."
artifacts = [{ path = "development/epics/epic-29-first-slice-acceptance/epic-29.contract.yaml" }]
checks = []
captured = []
```
