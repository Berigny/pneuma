# E49-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-49"
goal = "Epic 49 contract and claim register. Finalise and hand off."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-49-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/epics/epic-49-capture-card-reliability/findings/99-review.md" },
  { path = "development/epics/epic-49-capture-card-reliability/claim-register.yaml" },
  { path = "development/epics/epic-49-capture-card-reliability/epic-49.contract.yaml" }
]
```

## Summary

**Role** reviewer. **Depends on** [E49-T01](E49-T01-fold-decision.md), [E49-T02](E49-T02-fold-repeats.md), [E49-T03](E49-T03-post-turn-check.md), [E49-T04](E49-T04-host-rerun.md).

**Origin** Epic 49 contract and claim register. Read the [contract](../epic-49.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Each host under test has a recorded rate of turns with exactly one stored capture whose text equals the answer, with its one-sided 95% lower bound against 95%, after folding and the post-turn check.
2. Read the linked Results at their pins. Test the overturn condition and record missing checks. Check every contract rule, named test, accepted handoff and current artifact against the candidate. Obtain a passing run for the review evidence.
3. Only then record review facts and completion through Hence. Give E19-T05 the rate per host and E26 the fold and the check as tested designs. The receiving reviewer accepts the handoff separately.

## Acceptance criteria

- [ ] RULE-49-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-49-capture-card-reliability/epic-49-capture-card-reliability.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-49-capture-card-reliability/epic-49-capture-card-reliability.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
