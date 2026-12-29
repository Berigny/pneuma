# E80-T03 · Check sourcesd sources independently

## Record

```record
trace = "ticket-walk/0"
subject = "task:sources"
context = "epic-80"
goal = "Owner request of 2026-12-29. Check sourcesd sources independently."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-80-03"
says = "Permit an ordinal proposal only and independently verify the subject, property, scope, current source and quoted value."
artifacts = [
  { path = "spikes/blind-recall/verified-maturation.md" },
  { path = "spikes/blind-recall/source_choice.py" },
  { path = "spikes/blind-recall/test_source_choice.py" },
  { path = "development/epics/epic-80-verified-maturation/findings/01-measurements.md" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_source_choice.py' -q", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/source_choice.py <archive> <alias>", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-80.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#verified-maturation).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/verified-maturation.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-80-03. Permit an ordinal proposal only and independently verify the subject, property, scope, current source and quoted value.

## Verification

~~~sh
hence query explain ready-sources development/epics/epic-80-verified-maturation/epic-80-verified-maturation.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_source_choice.py' -v
~~~

## Result

The same original source or abstention was returned for every provider and order. Independent review added scope and comparison regressions. The reader remains limited to a controlled catalogue. See the [local measurements](../findings/01-measurements.md).
