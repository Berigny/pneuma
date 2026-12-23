# E57-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-57"
goal = "Epic 57 contract and claim register. Finalise and hand off."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-57-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/epics/epic-57-borrowed-patterns/findings/99-review.md" },
  { path = "development/epics/epic-57-borrowed-patterns/claim-register.yaml" },
  { path = "development/epics/epic-57-borrowed-patterns/epic-57.contract.yaml" }
]
```

## Summary

**Role** reviewer. **Depends on** [E57-T01](E57-T01-patterns-decision.md), [E57-T02](E57-T02-term-fingerprint.md), [E57-T03](E57-T03-grade-needs.md), [E57-T04](E57-T04-formal-check.md).

**Origin** Epic 57 contract and claim register. Read the [contract](../epic-57.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Check the owner's decision, that no file or dependency comes from the other tool, that nothing but `inferred[]` reads a fingerprint, and that grades and the rule engine's results are byte-equal with each spike present.
2. Read the linked Results at their pins. Test the overturn condition and record missing checks. Check every contract rule, named test, accepted handoff and current artifact against the candidate. Obtain a passing run for the review evidence.
3. Only then record review facts and completion through Hence. Give E21 the fingerprint's figures as a candidate beside the models, E24 and E27 the explanation if the owner approves it for a tool result or the viewer, and E44 the formal check's findings. The receiving reviewer accepts the handoff separately.

## Acceptance criteria

- [ ] RULE-57-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-57-borrowed-patterns/epic-57-borrowed-patterns.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-57-borrowed-patterns/epic-57-borrowed-patterns.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
