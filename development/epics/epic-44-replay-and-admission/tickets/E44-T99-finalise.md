# E44-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-44"
goal = "Epic 44 contract and claim register. Finalise and hand off."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-44-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/epics/epic-44-replay-and-admission/findings/99-review.md" },
  { path = "development/epics/epic-44-replay-and-admission/claim-register.yaml" },
  { path = "development/epics/epic-44-replay-and-admission/epic-44.contract.yaml" }
]
```

## Summary

**Role** reviewer. **Depends on** E44-T01, E44-T02, E44-T03, E44-T04, E44-T05, E44-T06, E16-T99 accepted, E21-T99 accepted.

**Origin** Epic 44 contract and claim register. Read the [contract](../epic-44.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Review the counting choice, default decay, quote settings, taint and abstention order with the owner. Cite the recorded choices or existing decisions. A behaviour change requires a separate approved implementation and a replay comparison before handoff. E16 supplies final verification and E21 supplies labelled limits.
2. Read the linked Results at their pins. Test the overturn condition and record missing checks. Check every contract rule, named test, accepted handoff and current artifact against the candidate. Obtain a passing run for the review evidence.
3. Only then record review facts and completion through Hence. Give E17-T01 the revision, job links, decisions, exclusions and replay instructions. The receiving reviewer accepts the handoff separately.

## Acceptance criteria

- [ ] RULE-44-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
