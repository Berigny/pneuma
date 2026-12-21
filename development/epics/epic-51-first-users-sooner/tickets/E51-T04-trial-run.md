# E51-T04 · Run the trial and measure return

## Record

```record
trace = "ticket-walk/0"
subject = "task:trial-run"
context = "epic-51"
goal = "E51-T01's decision. Run the trial and measure return."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-51-04"
says = "The trial's participant count, dates, questions and second-week return are recorded with none of their content in the repository, and each problem is filed against its owning epic."
artifacts = [
  { path = "development/epics/epic-51-first-users-sooner/findings/02-trial-run.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E51-T03](E51-T03-trial-build.md).

**Origin** E51-T01's decision. Read the [contract](../epic-51.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Run the trial as decided.
2. Record whether each person used recall again in the second week, from their own answers.
3. File each problem against its epic.

## Acceptance criteria

- [ ] RULE-51-04. The trial's participant count, dates, questions and second-week return are recorded with none of their content in the repository, and each problem is filed against its owning epic.

## Verification

```sh
hence query explain ready-trial-run development/epics/epic-51-first-users-sooner/epic-51-first-users-sooner.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
