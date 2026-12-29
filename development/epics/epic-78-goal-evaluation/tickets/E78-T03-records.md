# E78-T03 · Compare complete proposals by task

## Record

```record
trace = "ticket-walk/0"
subject = "task:records"
context = "epic-78"
goal = "Owner request of 2026-12-29. Compare complete proposals by task."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-78-03"
says = "Capture matched proposals as real records and evaluate the task, literal, subject, field, place, prior value and source independently."
artifacts = [
  { path = "spikes/blind-recall/goal-evaluation.md" },
  { path = "spikes/blind-recall/goal_panel.py" },
  { path = "spikes/blind-recall/goal_capture.py" },
  { path = "spikes/blind-recall/goal_options.py" },
  { path = "spikes/blind-recall/test_goal_capture.py" },
  { path = "spikes/blind-recall/provider_trial.py" },
  { path = "spikes/blind-recall/generate.mjs" },
  { path = "development/epics/epic-78-goal-evaluation/findings/01-measurements.md" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_goal_capture.py' -q", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/goal_capture.py <archive> calibration <bridge> <manifest> --mode free", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/goal_capture.py <archive>/choice calibration <bridge> <manifest> --mode choice", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/goal_capture.py <archive> evaluation <bridge> <manifest> --mode free", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/goal_capture.py <archive>/choice evaluation <bridge> <manifest> --mode choice", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-78.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#goal-evaluation).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/goal-evaluation.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-78-03. Capture matched proposals as real records and evaluate the task, literal, subject, field, place, prior value and source independently.

## Verification

~~~sh
hence query explain ready-records development/epics/epic-78-goal-evaluation/epic-78-goal-evaluation.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_goal_capture.py' -v
~~~

## Result

See the [local comparison](../findings/01-measurements.md) at implementation revision `bbaf733`. No CI support is claimed.
