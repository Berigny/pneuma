# E59-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-59"
goal = "Epic 59 contract and claim register. Finalise and hand off."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-59-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/epics/epic-59-order-and-fact-axes/findings/99-review.md" },
  { path = "development/epics/epic-59-order-and-fact-axes/claim-register.yaml" },
  { path = "development/epics/epic-59-order-and-fact-axes/epic-59.contract.yaml" }
]
```

## Summary

**Role** reviewer. **Depends on** [E59-T01](E59-T01-axes-decision.md), [E59-T02](E59-T02-order-on-eval.md), [E59-T03](E59-T03-axes-probes.md), [E59-T04](E59-T04-fact-axes.md), [E59-T05](E59-T05-question-to-place.md), [E59-T06](E59-T06-ranges-working-set.md), [E59-T07](E59-T07-axes-measure.md), [E59-T08](E59-T08-sources-decision.md), [E59-T09](E59-T09-stated-facts.md), [E59-T10](E59-T10-paired-sources.md).

**Origin** Epic 59 contract and claim register. Read the [contract](../epic-59.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Check the owner's decisions, that each figure of the eval is byte-equal with every switch off, that the index returns exactly what a plain filter returns, that no question is answered from its place alone, and that every figure the audit projected is marked as measured or not measured.
2. Read the linked Results at their pins. Test the overturn condition and record missing checks. Check every contract rule, named test, accepted handoff and current artifact against the candidate. Obtain a passing run for the review evidence.
3. Only then record review facts and completion through Hence. Give E15-T01 the order's figures, E47-T05 the index as an option with its measured effect, E52-T99 the owner's decisions on the sources of facts, and E50-T01 the answer on pastes. The receiving reviewer accepts the handoff separately.

## Acceptance criteria

- [ ] RULE-59-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
