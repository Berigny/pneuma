# E48-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-48"
goal = "Epic 48 contract and claim register. Finalise and hand off."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-48-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/epics/epic-48-compact-index/findings/99-review.md" },
  { path = "development/epics/epic-48-compact-index/claim-register.yaml" },
  { path = "development/epics/epic-48-compact-index/epic-48.contract.yaml" }
]
```

## Summary

**Role** reviewer. **Depends on** [E48-T01](E48-T01-record-handles.md), [E48-T02](E48-T02-compact-postings.md), [E48-T03](E48-T03-compact-snapshot.md).

**Origin** Epic 48 contract and claim register. Read the [contract](../epic-48.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. The scale job at 50,000 records reports index memory at most 300 MB, recall's hits, order, explanations and abstentions are byte-equal to the current index on the same vault, and the snapshot loads within 2 s.
2. Read the linked Results at their pins. Test the overturn condition and record missing checks. Check every contract rule, named test, accepted handoff and current artifact against the candidate. Obtain a passing run for the review evidence.
3. Only then record review facts and completion through Hence. Give E09-T03 the revision, the scale job run and the memory figure for the Gate C rerun. E09-T03 now waits for this handoff. The receiving reviewer accepts the handoff separately.

## Acceptance criteria

- [ ] RULE-48-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-48-compact-index/epic-48-compact-index.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-48-compact-index/epic-48-compact-index.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

The engineering records and the passing scale and Rust jobs at `ed47ad1` were checked. The required full-size recall comparison is the remaining handoff check. The review records the exact evidence and the condition that would block acceptance. [Review](../findings/99-review.md)
