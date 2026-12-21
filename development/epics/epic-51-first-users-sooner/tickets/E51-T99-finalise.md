# E51-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-51"
goal = "Epic 51 contract and claim register. Finalise and hand off."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-51-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/epics/epic-51-first-users-sooner/findings/99-review.md" },
  { path = "development/epics/epic-51-first-users-sooner/claim-register.yaml" },
  { path = "development/epics/epic-51-first-users-sooner/epic-51.contract.yaml" }
]
```

## Summary

**Role** reviewer. **Depends on** [E51-T01](E51-T01-trial-decision.md), [E51-T02](E51-T02-plain-cues.md), [E51-T03](E51-T03-trial-build.md), [E51-T04](E51-T04-trial-run.md), [E51-T05](E51-T05-process-tiers.md).

**Origin** Epic 51 contract and claim register. Read the [contract](../epic-51.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Either the owner has declined an early trial, or a recorded trial has run with its scope, exclusions and second-week return; and the process split is decided either way.
2. Read the linked Results at their pins. Test the overturn condition and record missing checks. Check every contract rule, named test, accepted handoff and current artifact against the candidate. Obtain a passing run for the review evidence.
3. Only then record review facts and completion through Hence. Give E23, E24 and E27 the trial's findings and the plain wording. Give `development/INITIATION.md` and CI the process decision if it is approved. The receiving reviewer accepts the handoff separately.

## Acceptance criteria

- [ ] RULE-51-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-51-first-users-sooner/epic-51-first-users-sooner.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-51-first-users-sooner/epic-51-first-users-sooner.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
