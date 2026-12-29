# E79-T02 · Check subjects and foundation domains

## Record

```record
trace = "ticket-walk/0"
subject = "task:domains"
context = "epic-79"
goal = "Owner request of 2026-12-29. Check subjects and foundation domains."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-79-02"
says = "Keep capture mode distinct from the interpreted property and check scoped identity, literal, conflicts and revisions for writes and reads."
artifacts = [
  { path = "spikes/blind-recall/domain-performance.md" },
  { path = "spikes/blind-recall/domain_check.py" },
  { path = "spikes/blind-recall/domain_cycle.py" },
  { path = "spikes/blind-recall/test_domain_check.py" },
  { path = "development/epics/epic-79-domain-performance/findings/01-measurements.md" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_domain_check.py' -q", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/domain_cycle.py <archive> --bridge <bridge>", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/domain_cycle.py <archive>", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-79.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#domain-performance).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/domain-performance.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-79-02. Keep capture mode distinct from the interpreted property and check scoped identity, literal, conflicts and revisions for writes and reads.

## Verification

~~~sh
hence query explain ready-domains development/epics/epic-79-domain-performance/epic-79-domain-performance.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_domain_check.py' -v
~~~

## Result

See the [local comparison](../findings/01-measurements.md). Main trial at `8e770a9`. The later order check is exploratory. CI evidence remains outstanding.
