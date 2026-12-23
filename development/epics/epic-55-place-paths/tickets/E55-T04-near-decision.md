# E55-T04 · Decide whether recall may try a finer order and a spread notice

## Record

```record
trace = "ticket-walk/0"
subject = "task:near-decision"
context = "epic-55"
goal = "Third audit sections 4.2 and 4.5 and design section 7. Decide whether recall's order and notice may be tried with the new measures."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-55-04"
says = "The owner's decision says whether `near` may be tried with steps and shared modes after shared depth, whether an inferred list may carry a notice of how far apart its places lie, that both stay behind a switch outside the shipped order until measured, and whether AGENTS.md gains the limits of E55-T03."
artifacts = [
  { path = "docs/decisions.md" }
]
```

## Summary

**Role** reviewer. **Depends on** [E55-T01](E55-T01-path-order.md), [E55-T02](E55-T02-steps-between.md), [E55-T03](E55-T03-arithmetic-limits.md).

**Origin** Third audit sections 4.2 and 4.5 and design section 7. Read the [contract](../epic-55.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Put the question to the owner. Design section 7 orders hits within a tier by shared depth with `near`. The finer order adds keys after it and changes which of two tied hits comes first, so it needs a new recall version before it ships. Show the ties it breaks, from E55-T02.
2. Put the notice and the AGENTS.md line beside it. Similarity only proposes; the notice would be a label on `inferred[]` and nothing more.
3. Record the decision and assert `finer-near-approved` once it is in `docs/decisions.md`.

## Acceptance criteria

- [ ] RULE-55-04. The owner's decision says whether `near` may be tried with steps and shared modes after shared depth, whether an inferred list may carry a notice of how far apart its places lie, that both stay behind a switch outside the shipped order until measured, and whether AGENTS.md gains the limits of E55-T03.

## Verification

```sh
hence query explain ready-near-decision development/epics/epic-55-place-paths/epic-55-place-paths.spl
hence task assert '(given finer-near-approved)' development/epics/epic-55-place-paths/epic-55-place-paths.spl --agent reviewer --task near-decision
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before putting the question. Record the owner's words in `docs/decisions.md` and pin this record at the commit that adds them. A decision is not evidence that anything works: the tickets it unblocks carry that.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Decided in part, not closed (2026-12-23).** The owner said to go ahead with the new epics ([decisions](../../../../docs/decisions.md#the-third-audits-epics-go-ahead)). It is read as: the finer order and the spread notice may be tried behind a switch once recall in full arrives. `finer-near-approved` is asserted. The line for AGENTS.md is not decided and waits for E55-T03's draft. The answer came before E55-T01 to T03 closed. The record is pinned once a CI run passes at the commit that adds the decision.

**The line for AGENTS.md is decided (2026-12-24).** Asked whether AGENTS.md should gain the line E55-T03 drafted, the owner answered yes ([decisions](../../../../docs/decisions.md#five-answers-on-the-third-audits-work)). It is added under Meaning as drafted. Nothing of this ticket is left undecided; it still waits for E55-T01 to T03 to close and for a CI run that passes.
