# E75-T01 · Bound rare recovery

## Record

```record
trace = "ticket-walk/0"
subject = "task:neutral"
context = "epic-75"
goal = "Owner request of 2026-12-29. Bound rare recovery."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-75-01"
says = "Use a closed grammar for prior requests, retain objections and report paired historical source and hold outcomes."
artifacts = [
  { path = "spikes/blind-recall/model-continuity.md" },
  { path = "spikes/blind-recall/neutral.py" },
  { path = "spikes/blind-recall/test_neutral.py" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_neutral.py' -q", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/neutral.py", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-75.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#model-continuity).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/model-continuity.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-75-01. Use a closed grammar for prior requests, retain objections and report paired historical source and hold outcomes.

## Verification

~~~sh
hence query explain ready-neutral development/epics/epic-75-model-continuity/epic-75-model-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_neutral.py' -v
~~~

## Result

See [the local comparison](../findings/01-measurements.md) at `cf7fabc`. The local checks carry no CI support.
