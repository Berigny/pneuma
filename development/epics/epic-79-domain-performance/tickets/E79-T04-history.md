# E79-T04 · Replay per-task performance histories

## Record

```record
trace = "ticket-walk/0"
subject = "task:history"
context = "epic-79"
goal = "Owner request of 2026-12-29. Replay per-task performance histories."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-79-04"
says = "Record per-task results separately and freeze selection before scoring held-out proposals against independent decisions."
artifacts = [
  { path = "spikes/blind-recall/domain-performance.md" },
  { path = "spikes/blind-recall/domain_run.py" },
  { path = "spikes/blind-recall/test_domain_run.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-79.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#domain-performance).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/domain-performance.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-79-04. Record per-task results separately and freeze selection before scoring held-out proposals against independent decisions.

## Verification

~~~sh
hence query explain ready-history development/epics/epic-79-domain-performance/epic-79-domain-performance.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_domain_run.py' -v
~~~

## Result

No measurements recorded yet.
