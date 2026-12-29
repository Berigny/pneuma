# E76-T01 · Recognise earlier requests

## Record

```record
trace = "ticket-walk/0"
subject = "task:intent"
context = "epic-76"
goal = "Owner request of 2026-12-29. Recognise earlier requests."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-76-01"
says = "Discharge only bounded prior requests and keep changes, doubt, objections and inaccessible records effective."
artifacts = [
  { path = "spikes/blind-recall/intent-continuity.md" },
  { path = "spikes/blind-recall/intent.py" },
  { path = "spikes/blind-recall/test_intent.py" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_intent.py' -q", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/intent_run.py <archive> --development", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-76.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#intent-continuity).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/intent-continuity.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-76-01. Discharge only bounded prior requests and keep changes, doubt, objections and inaccessible records effective.

## Verification

~~~sh
hence query explain ready-intent development/epics/epic-76-intent-continuity/epic-76-intent-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_intent.py' -v
~~~

## Result

See [the local comparison](../findings/01-measurements.md). Frozen reader at `864cfbb`, runner at `cfb1d38`. These checks carry no CI support.
