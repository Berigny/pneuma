# E55-T06 · Report how far apart an inferred list's places lie

## Record

```record
trace = "ticket-walk/0"
subject = "task:spread-notice"
context = "epic-55"
goal = "Third audit section 4.5 and design section 7. Label an inferred list with how far apart its places lie, as a notice only."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-55-06"
says = "Behind the switch, recall's notice gives for an inferred list the number of blocks and of kinds its places span, the least shared depth and the sum of steps between them, in whole numbers. A test shows no rule, grade, order or abstention reads it. The audit's four bands are tried on the eval's queries before any is named in a result."
artifacts = [
  { path = "crates/pneuma-recall/src/answer.rs" },
  { path = "docs/contracts/recall.md" },
  { path = "development/epics/epic-55-place-paths/findings/06-spread-notice.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E55-T04](E55-T04-near-decision.md), E15-T99 accepted.

**Origin** Third audit section 4.5 and design section 7. Read the [contract](../epic-55.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Count from the places of the list's records, at most five: blocks, kinds, least shared depth and summed steps.
2. Similarity never becomes evidence (AGENTS.md). Add a test that the rule engine's facts and recall's hits are byte-equal with the notice on and off.
3. The audit's bands separated a generator built to separate them. Report how the eval's queries fall, and name no band that real overlap blurs.

## Acceptance criteria

- [ ] RULE-55-06. Behind the switch, recall's notice gives for an inferred list the number of blocks and of kinds its places span, the least shared depth and the sum of steps between them, in whole numbers. A test shows no rule, grade, order or abstention reads it. The audit's four bands are tried on the eval's queries before any is named in a result.

## Verification

```sh
hence query explain ready-spread-notice development/epics/epic-55-place-paths/epic-55-place-paths.spl
cargo test --locked -p pneuma-recall
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
