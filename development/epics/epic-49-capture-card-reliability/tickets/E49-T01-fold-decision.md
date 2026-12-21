# E49-T01 · Decide what the 95% measures when repeats fold

## Record

```record
trace = "ticket-walk/0"
subject = "task:fold-decision"
context = "epic-49"
goal = "E19-T04's eval and design section 10, capture cards. Decide what the 95% measures when repeats fold."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-49-01"
says = "The owner's decision in `docs/decisions.md` says whether a repeated call with the same session and text in one turn folds into one capture, what happens to a repeat with different text, and whether the rate counts stored captures or model calls."
artifacts = [
  { path = "docs/decisions.md" }
]
```

## Summary

**Role** reviewer. **Depends on** none.

**Origin** E19-T04's eval and design section 10, capture cards. Read the [contract](../epic-49.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Put E19-T04's eight misses and the folded counts to the owner.
2. Record the decision, and assert `capture-fold-approved` once it is in `docs/decisions.md`.

## Acceptance criteria

- [ ] RULE-49-01. The owner's decision in `docs/decisions.md` says whether a repeated call with the same session and text in one turn folds into one capture, what happens to a repeat with different text, and whether the rate counts stored captures or model calls.

## Verification

```sh
hence query explain ready-fold-decision development/epics/epic-49-capture-card-reliability/epic-49-capture-card-reliability.spl
hence task assert '(given capture-fold-approved)' development/epics/epic-49-capture-card-reliability/epic-49-capture-card-reliability.spl --agent reviewer --task fold-decision
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before putting the question. Record the owner's words in `docs/decisions.md` and pin this record at the commit that adds them. A decision is not evidence that anything works: the tickets it unblocks carry that.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
