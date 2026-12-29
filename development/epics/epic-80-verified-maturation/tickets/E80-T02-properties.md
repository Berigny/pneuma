# E80-T02 · Interpret the requested property

## Record

```record
trace = "ticket-walk/0"
subject = "task:properties"
context = "epic-80"
goal = "Owner request of 2026-12-29. Interpret the requested property."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-80-02"
says = "Resolve properties across six synthetic domains while preserving ambiguity, correction history and scoped identity."
artifacts = [
  { path = "spikes/blind-recall/verified-maturation.md" },
  { path = "spikes/blind-recall/property_read.py" },
  { path = "spikes/blind-recall/parallel_read.py" },
  { path = "spikes/blind-recall/test_property_read.py" },
  { path = "development/epics/epic-80-verified-maturation/findings/01-measurements.md" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_property_read.py' -q", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-80.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#verified-maturation).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/verified-maturation.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-80-02. Resolve properties across six synthetic domains while preserving ambiguity, correction history and scoped identity.

## Verification

~~~sh
hence query explain ready-properties development/epics/epic-80-verified-maturation/epic-80-verified-maturation.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_property_read.py' -v
~~~

## Result

The reviewed reader verified 12 of 24 fresh positives including nine visual cases and held all eight required holds. The separate address controls use three languages and two explicit request forms per language. See the [local measurements](../findings/01-measurements.md).
