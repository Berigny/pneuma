# E67-T04 · Find supporting turns from ordinary questions

## Record

```record
trace = "ticket-walk/0"
subject = "task:proposals"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Find supporting turns from ordinary questions."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-04"
says = "Rank natural questions lexically and with a separate local vector proposal channel. Measure top twenty support, ambiguity, failures and cost on authored controls. Never promote similarity to evidence."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/04-proposals.md" },
  { path = "spikes/blind-recall/proposals.py" },
  { path = "spikes/blind-recall/test_proposals.py" },
  { path = ".github/workflows/ci.yml" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p test_*.py -v", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-67.contract.yaml), [claim register](../claim-register.yaml), [scope](../findings/SYNTHESIS.md) and [reader interface](../../../../spikes/blind-recall/README.md).

## Tasks

Implement proposals.py and test_proposals.py in spikes/blind-recall. Keep a reusable local vector input seam. Compare lexical and hybrid ordering, repeated names, multiple topics and clarification. Keep unmeasured model results explicit.

## Acceptance criteria

- [ ] RULE-67-04. Rank natural questions lexically and with a separate local vector proposal channel. Measure top twenty support, ambiguity, failures and cost on authored controls. Never promote similarity to evidence.

## Verification

```sh
hence query explain ready-proposals development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
python3 -I -m unittest discover -s spikes/blind-recall -p 'test_*.py'
```

## Result

Local checks and exclusions are in [the comparison](../findings/04-proposals.md). Named CI captures at the checked revision are still required.
