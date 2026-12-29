# E75-T02 · Script continuity probes

## Record

```record
trace = "ticket-walk/0"
subject = "task:histories"
context = "epic-75"
goal = "Owner request of 2026-12-29. Script continuity probes."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-75-02"
says = "Cover facts, rare facts, preferences, a decision, work, changes and conflict across four phases with separate scoring keys."
artifacts = [
  { path = "spikes/blind-recall/model-continuity.md" },
  { path = "spikes/blind-recall/switch_panel.py" },
  { path = "spikes/blind-recall/test_switch_panel.py" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_switch_panel.py' -q", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-75.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#model-continuity).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/model-continuity.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-75-02. Cover facts, rare facts, preferences, a decision, work, changes and conflict across four phases with separate scoring keys.

## Verification

~~~sh
hence query explain ready-histories development/epics/epic-75-model-continuity/epic-75-model-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_switch_panel.py' -v
~~~

## Result

See [the local comparison](../findings/01-measurements.md) at `cf7fabc`. The local checks carry no CI support.
