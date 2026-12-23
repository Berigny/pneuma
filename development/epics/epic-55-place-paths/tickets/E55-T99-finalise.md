# E55-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-55"
goal = "Epic 55 contract and claim register. Finalise and hand off."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-55-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/epics/epic-55-place-paths/findings/99-review.md" },
  { path = "development/epics/epic-55-place-paths/claim-register.yaml" },
  { path = "development/epics/epic-55-place-paths/epic-55.contract.yaml" }
]
```

## Summary

**Role** reviewer. **Depends on** [E55-T01](E55-T01-path-order.md), [E55-T02](E55-T02-steps-between.md), [E55-T03](E55-T03-arithmetic-limits.md), [E55-T04](E55-T04-near-decision.md), [E55-T05](E55-T05-filter-and-order.md), [E55-T06](E55-T06-spread-notice.md).

**Origin** Epic 55 contract and claim register. Read the [contract](../epic-55.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Check the every-pair test, the vectors in Python and Rust, that recall is byte-equal with the switch off, and that no rule reads the notice.
2. Read the linked Results at their pins. Test the overturn condition and record missing checks. Check every contract rule, named test, accepted handoff and current artifact against the candidate. Obtain a passing run for the review evidence.
3. Only then record review facts and completion through Hence. Give E15-T01 the path numbering and the measured filter, and the owner the comparison for a decision on recall's order under a new recall version. The receiving reviewer accepts the handoff separately.

## Acceptance criteria

- [ ] RULE-55-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-55-place-paths/epic-55-place-paths.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-55-place-paths/epic-55-place-paths.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
