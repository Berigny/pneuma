# E47-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-47"
goal = "Epic 47 contract and claim register. Finalise and hand off."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-47-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/epics/epic-47-assistant-eval/findings/99-review.md" },
  { path = "development/epics/epic-47-assistant-eval/claim-register.yaml" },
  { path = "development/epics/epic-47-assistant-eval/epic-47.contract.yaml" }
]
```

## Summary

**Role** reviewer. **Depends on** [E47-T01](E47-T01-synthetic-person.md), [E47-T02](E47-T02-eval-harness.md), [E47-T03](E47-T03-first-run.md), [E47-T04](E47-T04-full-run.md), [E47-T05](E47-T05-eval-findings.md).

**Origin** Epic 47 contract and claim register. Read the [contract](../epic-47.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. A report answers each question of the [proposal](../../../../docs/proposed-assistant-eval.md) with numbers for the vault and each baseline, at a named revision, from a seed anyone can rerun. Every confirmed gap has its smallest synthetic case.
2. Read the linked Results at their pins. Test the overturn condition and record missing checks. Check every contract rule, named test, accepted handoff and current artifact against the candidate. Obtain a passing run for the review evidence.
3. Only then record review facts and completion through Hence. Give E52-T01 the first run's findings and E52-T07 the harness. Give the owner the full report and its options. The receiving reviewer accepts the handoff separately.

## Acceptance criteria

- [ ] RULE-47-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-47-assistant-eval/epic-47-assistant-eval.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-47-assistant-eval/epic-47-assistant-eval.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
