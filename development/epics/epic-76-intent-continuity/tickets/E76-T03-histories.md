# E76-T03 · Write independent histories

## Record

```record
trace = "ticket-walk/0"
subject = "task:histories"
context = "epic-76"
goal = "Owner request of 2026-12-29. Write independent histories."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-76-03"
says = "Check two independent longer scripts with delayed single mentions, changes, competing readings and required silence."
artifacts = [
  { path = "spikes/blind-recall/intent-continuity.md" },
  { path = "spikes/blind-recall/intent_panel.py" },
  { path = "spikes/blind-recall/test_intent_panel.py" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_intent_panel.py' -q", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-76.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#intent-continuity).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/intent-continuity.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-76-03. Check two independent longer scripts with delayed single mentions, changes, competing readings and required silence.

## Verification

~~~sh
hence query explain ready-histories development/epics/epic-76-intent-continuity/epic-76-intent-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_intent_panel.py' -v
~~~

## Result

See [the local comparison](../findings/01-measurements.md). Frozen reader at `864cfbb`, runner at `cfb1d38`. These checks carry no CI support.
