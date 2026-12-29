# E78-T01 · Measure gaps to a target grade

## Record

```record
trace = "ticket-walk/0"
subject = "task:counts"
context = "epic-78"
goal = "Owner request of 2026-12-29. Measure gaps to a target grade."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-78-01"
says = "Recount observed write receipts, report missing evidence for the target and keep display scores separate from utility."
artifacts = [
  { path = "spikes/blind-recall/goal-evaluation.md" },
  { path = "spikes/blind-recall/goal_scores.py" },
  { path = "spikes/blind-recall/test_goal_scores.py" },
  { path = "development/epics/epic-78-goal-evaluation/findings/01-measurements.md" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_goal_scores.py' -q", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-78.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#goal-evaluation).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/goal-evaluation.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-78-01. Recount observed write receipts, report missing evidence for the target and keep display scores separate from utility.

## Verification

~~~sh
hence query explain ready-counts development/epics/epic-78-goal-evaluation/epic-78-goal-evaluation.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_goal_scores.py' -v
~~~

## Result

See the [local comparison](../findings/01-measurements.md) at implementation revision `bbaf733`. No CI support is claimed.
