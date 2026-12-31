# E91-T99 · Contribution-economy review

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-91"
goal = "Review the economic rules: rewards follow independently evidenced benefit, reputation is not transferable authority, and later evidence of harm or regression updates contributor and evaluator standing."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-91-99"
says = "The review checks that rewards follow independently evidenced benefit rather than usage, engagement or computation consumed, that reputation is not transferable authority, and that later evidence of harm or regression updates contributor and evaluator standing."
artifacts = [
  { path = "development/epics/epic-91-contribution-economy/epic-91.contract.yaml" },
  { path = "docs/pneumeral-roadmap.md" }
]
checks = [{ command = "Not run: waits for E91-T01 and T02", by = "local" }]
captured = []
```

## Summary

**Role** reviewer. **Target** the contribution-economy review. **Depends on** E91-T01 and E91-T02.

## Tasks

1. Check the task contract, contribution records, evaluation and compensation evidence against the constitutional decisions.
2. Refuse rewards tied to raw usage, engagement or computation consumed, transferable reputation, or incentives to retain sensitive history for valuation.
3. Confirm that later evidence of harm or regression updates contributor and evaluator standing by evidence.

## Acceptance criteria

- [ ] RULE-91-99. The review checks that rewards follow independently evidenced benefit rather than usage, engagement or computation consumed, that reputation is not transferable authority, and that later evidence of harm or regression updates contributor and evaluator standing.

## Verification

```sh
HENCE_AGENT=reviewer hence task complete finalise development/epics/epic-91-contribution-economy/epic-91-contribution-economy.spl --agent reviewer
```

## Result

Not started.
