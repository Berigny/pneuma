# E78-T04 · Select a provider on earlier evidence

## Record

```record
trace = "ticket-walk/0"
subject = "task:selection"
context = "epic-78"
goal = "Owner request of 2026-12-29. Select a provider on earlier evidence."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-78-04"
says = "Freeze task choices on calibration only, compare against fixed providers on new cases and abstain on inadequate or unsafe evidence."
artifacts = [
  { path = "spikes/blind-recall/goal-evaluation.md" },
  { path = "spikes/blind-recall/goal_select.py" },
  { path = "spikes/blind-recall/goal_run.py" },
  { path = "spikes/blind-recall/test_goal_select.py" },
  { path = "development/epics/epic-78-goal-evaluation/findings/01-measurements.md" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_goal_select.py' -q", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/goal_run.py <archive> <manifest> <previous> --calibrate", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/goal_run.py <archive> <manifest> <previous> --verify", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-78.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#goal-evaluation).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/goal-evaluation.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-78-04. Freeze task choices on calibration only, compare against fixed providers on new cases and abstain on inadequate or unsafe evidence.

## Verification

~~~sh
hence query explain ready-selection development/epics/epic-78-goal-evaluation/epic-78-goal-evaluation.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_goal_select.py' -v
~~~

## Result

See the [local comparison](../findings/01-measurements.md) at implementation revision `bbaf733`. No CI support is claimed.
