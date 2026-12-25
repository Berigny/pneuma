# E60-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-60"
goal = "Epic 60 contract and claim register. Finalise and hand off."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/epics/epic-60-retention-and-abstention/findings/99-review.md" },
  { path = "development/epics/epic-60-retention-and-abstention/claim-register.yaml" },
  { path = "development/epics/epic-60-retention-and-abstention/epic-60.contract.yaml" }
]
```

## Summary

**Role** reviewer. **Depends on** [E60-T01](E60-T01-retrieval-diagnosis.md), [E60-T02](E60-T02-retention-replay.md), [E60-T03](E60-T03-corroboration.md), [E60-T04](E60-T04-longitudinal.md), [E60-T05](E60-T05-walk-axis.md), [E60-T06](E60-T06-class-affinity.md), [E60-T07](E60-T07-related-reader.md), [E60-T08](E60-T08-subject-from-words.md), [E60-T09](E60-T09-selective-affinity.md), [E60-T10](E60-T10-stated-facts.md).

**Origin** Epic 60 contract and claim register. Finalise and hand off. Read the [contract](../epic-60.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md).

## Tasks

1. Reproduce the controls and held-out comparisons from the recorded pins and named cases. Check for answer-key access, future information, duplicate denominators and blocked evidence.
2. Check every contract rule and try the overturn condition before accepting a handoff. Record any exclusions and missing measurements. Obtain a passing run for the review evidence before recording review facts through Hence.
3. Give E15 and E16 the measured trade-offs and replay cases, E47 the longitudinal split, and the owner the choice of any versioned rule. No product change follows from a comparison.

## Acceptance criteria

- [ ] RULE-60-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
```

Use the [ticket procedure](../../../INITIATION.md). Check readiness before starting. Cite named cases from a passing CI run at the pin. Keep local measurements under `checks`.

## Result

Record the revision, evidence, exclusions and reopening conditions at review.
