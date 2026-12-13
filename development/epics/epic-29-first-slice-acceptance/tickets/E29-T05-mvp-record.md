# E29-T05 · Record every MVP check

## Summary

**Role** reviewer. **Target** the MVP table (a) to (y), with each result and its evidence, and the conformance statement. **Depends on** [E29-T01](E29-T01-mvp-suite-on-app.md), [E29-T02](E29-T02-cross-client-checks.md), [E29-T03](E29-T03-app-no-network.md), [E29-T04](E29-T04-real-model-check.md) and [E29-T06](E29-T06-memory-comparison.md).

## Tasks

1. Gather the results of [E29-T01](E29-T01-mvp-suite-on-app.md) to [E29-T04](E29-T04-real-model-check.md) into one table of the 25 checks.
2. Give each check pass, fail or not run, with a link to its evidence: a CI run, a ticket Result or a recorded observation.
3. For each check that does not pass, record the owner's reason in `docs/decisions.md` and link it.
4. Write the conformance statement beside the table: the build, the rule versions, the vectors' hashes and the CI runs; the vault's rating (impact 2, action authority 1, dependency 2, state sensitivity 3) and each control that rating owes, with the check that shows it; and every check not run, listed as not run. It claims nothing about whether a model's words are true.
5. Beside the table, give [E29-T06](E29-T06-memory-comparison.md)'s comparison and its result against the criterion.

## Acceptance criteria

- [ ] RULE-29-01 and RULE-29-04. Each check (a) to (y) has a pass, fail or not-run result with its evidence.
- [ ] RULE-29-04. Any check that does not pass has the owner's recorded reason.
- [ ] RULE-29-04. The conformance statement names the build, rule versions, vector hashes and CI runs, maps each owed control to its check, and lists every check not run.

## Verification

On the owner's Mac, from the repository root, once the table is in the Result:

```sh
HENCE_AGENT=reviewer hence task complete mvp-record development/epics/epic-29-first-slice-acceptance/epic-29-first-slice-acceptance.spl --agent reviewer
```

## Notes

The checks are listed in [design 10](../../../../docs/design.md#mvp-checks). [Finding 01](../findings/01-mvp-map.md) maps each one to its foundation step and to the ticket that runs it here.

The conformance statement follows design 10, "What a conformance claim covers" ([decisions](../../../../docs/decisions.md), 2026-12-12). The controls the rating owes are session lineage ([E14-T06](../../epic-14-capture-and-verified-use/tickets/E14-T06-session-lineage.md)), recorded gaps ([E14-T07](../../epic-14-capture-and-verified-use/tickets/E14-T07-capture-gaps.md)) and erasure after a restore ([E08-T07](../../epic-08-erasure-and-recovery/tickets/E08-T07-erasure-survives-restore.md)), beside the consistency checks the verifier already makes.

## Result

Pending. Ticket verification not run.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:mvp-record"
context = "epic-29"
goal = "Every MVP check has a result with evidence, and the conformance statement lists what was not run."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-29-04"
says = "Each check (a) to (y) has a pass, fail or not-run result with its evidence."
artifacts = [{ path = "development/epics/epic-29-first-slice-acceptance/tickets/E29-T05-mvp-record.md", section = "Result" }]
checks = []
captured = []

[[claim]]
id = "conformance-statement"
says = "The conformance statement names versions and runs and lists checks not run."
artifacts = [{ path = "docs/design.md", section = "What a conformance claim covers" }]
checks = []
captured = []
```
