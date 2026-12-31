# E91-T02 · Bounded beneficial-work pilot

## Record

```record
trace = "ticket-walk/0"
subject = "task:beneficial-work-pilot"
context = "epic-91"
goal = "Phase F. Run one measurable public-interest task with a real budget, independent evaluation, voluntary adoption and later-regression handling."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-91-02"
says = "The bounded pilot has a named sponsor and beneficiary, a real budget, a baseline, quality and privacy constraints, a verification method, an outcome window where needed, a disclosure policy, an appeals route and a statement of foreseeable externalities."
artifacts = [
  { path = "development/epics/epic-91-contribution-economy/epic-91.contract.yaml" },
  { path = "docs/pneumeral-roadmap.md" }
]
checks = [{ command = "Not run: waits for E91-T01", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** the bounded beneficial-work pilot. **Depends on** E91-T01 and the owner's pilot choice.

## Tasks

1. Choose with the owner one bounded public-interest task: reproducible scientific computation, tested public-interest software remediation, or independently measured accessibility improvement.
2. Write the task contract: named sponsor and beneficiary, real budget, baseline, quality and privacy constraints, verification method, outcome window where needed, disclosure policy, appeals route and statement of foreseeable externalities.
3. Run the pilot with an independent contributor, independent evaluator and voluntary user adoption; compensation flows from the budget, and a later regression updates worker admission, contributor reputation and evaluator reputation by evidence.
4. Show an equivalent contributor on a different operator gets the same evaluation and compensation opportunity without a private agreement with the maintainer.

## Acceptance criteria

- [ ] RULE-91-02. The bounded pilot has a named sponsor and beneficiary, a real budget, a baseline, quality and privacy constraints, a verification method, an outcome window where needed, a disclosure policy, an appeals route and a statement of foreseeable externalities.

## Verification

```sh
HENCE_AGENT=engineer hence task complete beneficial-work-pilot development/epics/epic-91-contribution-economy/epic-91-contribution-economy.spl --agent engineer
```

## Result

Not started.
