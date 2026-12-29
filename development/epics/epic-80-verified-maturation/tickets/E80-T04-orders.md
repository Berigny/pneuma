# E80-T04 · Vary source order across providers

## Record

```record
trace = "ticket-walk/0"
subject = "task:orders"
context = "epic-80"
goal = "Owner request of 2026-12-29. Vary source order across providers."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-80-04"
says = "Compare new independent tasks across local providers and randomised source orders that preserve the history of each claim."
artifacts = [
  { path = "spikes/blind-recall/verified-maturation.md" },
  { path = "spikes/blind-recall/source_panel.py" },
  { path = "spikes/blind-recall/test_source_panel.py" },
  { path = "spikes/blind-recall/order_trial.py" },
  { path = "spikes/blind-recall/test_order_trial.py" },
  { path = "development/epics/epic-80-verified-maturation/findings/01-measurements.md" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_order_trial.py' -q", by = "local" },
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_source_panel.py' -q", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/order_trial.py <archive> <manifest> <alias>", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-80.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#verified-maturation).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/verified-maturation.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-80-04. Compare new independent tasks across local providers and randomised source orders that preserve the history of each claim.

## Verification

~~~sh
hence query explain ready-orders development/epics/epic-80-verified-maturation/epic-80-verified-maturation.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_order_trial.py' -v
~~~

## Result

Four local providers returned 512 responses. The best aggregate source-only result was 40 of 96 evaluation presentations including one of 24 required holds. No provider was selected. See the [local measurements](../findings/01-measurements.md).
