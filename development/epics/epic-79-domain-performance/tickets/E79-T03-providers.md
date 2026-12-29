# E79-T03 · Compare independent tasks across providers

## Record

```record
trace = "ticket-walk/0"
subject = "task:providers"
context = "epic-79"
goal = "Owner request of 2026-12-29. Compare independent tasks across providers."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-79-03"
says = "Collect matched generations from three local providers across four jobs on an independently authored and sealed panel."
artifacts = [
  { path = "spikes/blind-recall/domain-performance.md" },
  { path = "spikes/blind-recall/domain_panel.py" },
  { path = "spikes/blind-recall/domain_generation.py" },
  { path = "spikes/blind-recall/test_domain_panel.py" },
  { path = "development/epics/epic-79-domain-performance/findings/01-measurements.md" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_domain_panel.py' -q", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/domain_generation.py <archive> <manifest> b", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/domain_generation.py <archive> <manifest> d", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/domain_generation.py <archive> <manifest> e", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/domain_run.py <archive> capture --bridge <bridge>", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-79.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#domain-performance).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/domain-performance.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-79-03. Collect matched generations from three local providers across four jobs on an independently authored and sealed panel.

## Verification

~~~sh
hence query explain ready-providers development/epics/epic-79-domain-performance/epic-79-domain-performance.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_domain_panel.py' -v
~~~

## Result

See the [local comparison](../findings/01-measurements.md). Main trial at `8e770a9`. The later order check is exploratory. CI evidence remains outstanding.
