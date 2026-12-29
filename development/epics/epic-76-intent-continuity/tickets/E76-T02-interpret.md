# E76-T02 · Test four-axis interpretation

## Record

```record
trace = "ticket-walk/0"
subject = "task:interpret"
context = "epic-76"
goal = "Owner request of 2026-12-29. Test four-axis interpretation."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-76-02"
says = "Compare scoped alternative readings by scan and index, using the rule engine and original citations without admitting similarity."
artifacts = [
  { path = "spikes/blind-recall/intent-continuity.md" },
  { path = "spikes/blind-recall/interpret.py" },
  { path = "spikes/blind-recall/test_interpret.py" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_interpret.py' -q", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/intent_measure.py <archive>", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-76.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#intent-continuity).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/intent-continuity.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-76-02. Compare scoped alternative readings by scan and index, using the rule engine and original citations without admitting similarity.

## Verification

~~~sh
hence query explain ready-interpret development/epics/epic-76-intent-continuity/epic-76-intent-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_interpret.py' -v
~~~

## Result

See [the local comparison](../findings/01-measurements.md). Frozen reader at `864cfbb`, runner at `cfb1d38`. These checks carry no CI support.
