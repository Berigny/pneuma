# E46-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-46"
goal = "Epic 46 contract and claim register. Finalise and hand off."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-46-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/epics/epic-46-category-experiments/findings/99-review.md" },
  { path = "development/epics/epic-46-category-experiments/claim-register.yaml" },
  { path = "development/epics/epic-46-category-experiments/epic-46.contract.yaml" }
]
```

## Summary

**Role** reviewer. **Depends on** E46-T01, E46-T02, E46-T03, E46-T04.

**Origin** Epic 46 contract and claim register. Read the [contract](../epic-46.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Deliver the comparative report and explicit counterexamples. Record what needs an owner choice or later calibration. The existing rule may remain when evidence is insufficient, with unsafe automatic actions disabled. E29 acceptance remains independently required for E30.
2. Read the linked Results at their pins. Test the overturn condition and record missing checks. Check every contract rule, named test, accepted handoff and current artifact against the candidate. Obtain a passing run for the review evidence.
3. Only then record review facts and completion through Hence. Give E30-T01 the revision, job links, decisions, exclusions and replay instructions. The receiving reviewer accepts the handoff separately.

## Acceptance criteria

- [ ] RULE-46-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-46-category-experiments/epic-46-category-experiments.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-46-category-experiments/epic-46-category-experiments.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
