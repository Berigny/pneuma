# E45-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-45"
goal = "Epic 45 contract and claim register. Finalise and hand off."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-45-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/epics/epic-45-rigour-review/findings/99-review.md" },
  { path = "development/epics/epic-45-rigour-review/claim-register.yaml" },
  { path = "development/epics/epic-45-rigour-review/epic-45.contract.yaml" }
]
```

## Summary

**Role** reviewer. **Depends on** E45-T01, E45-T02, E45-T03.

**Origin** Epic 45 contract and claim register. Read the [contract](../epic-45.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Check findings 02 to 04 against the exact revisions. Separate limitations assigned to later platforms from failures on the selected Mac paths. Require an independently reproducible evidence table before recommending the app start.
2. Read the linked Results at their pins. Test the overturn condition and record missing checks. Check every contract rule, named test, accepted handoff and current artifact against the candidate. Obtain a passing run for the review evidence.
3. Only then record review facts and completion through Hence. Give E23-T01 the revision, job links, decisions, exclusions and replay instructions. The receiving reviewer accepts the handoff separately.

## Acceptance criteria

- [ ] RULE-45-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-45-rigour-review/epic-45-rigour-review.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-45-rigour-review/epic-45-rigour-review.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
