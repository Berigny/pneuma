# E79-T01 · Measure evidence after verified use

## Record

```record
trace = "ticket-walk/0"
subject = "task:maturation"
context = "epic-79"
goal = "Owner request of 2026-12-29. Measure evidence after verified use."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-79-01"
says = "Bind verified uses to observed source and reply bytes and replay the count progression with negative controls."
artifacts = [
  { path = "spikes/blind-recall/domain-performance.md" },
  { path = "spikes/blind-recall/use_trial.py" },
  { path = "spikes/blind-recall/test_use_trial.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-79.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#domain-performance).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/domain-performance.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-79-01. Bind verified uses to observed source and reply bytes and replay the count progression with negative controls.

## Verification

~~~sh
hence query explain ready-maturation development/epics/epic-79-domain-performance/epic-79-domain-performance.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_use_trial.py' -v
~~~

## Result

No measurements recorded yet.
