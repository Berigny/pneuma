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
  { path = "spikes/blind-recall/test_domain_panel.py" }
]
checks = []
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

No measurements recorded yet.
