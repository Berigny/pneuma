# E73-T04 · Keep and rescore individual provider responses

## Record

```record
trace = "ticket-walk/0"
subject = "task:generations"
context = "epic-73"
goal = "Owner request of 2026-12-28. Keep and rescore individual provider responses."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-73-04"
says = "Compare bare and structured inputs under identical instructions and test constrained prose separately. Retain each raw response before scoring. Reproduce per-provider scores, with omissions, mismatches, timing and byte counts."
artifacts = [
  { path = "spikes/blind-recall/cited-answers.md" },
  { path = "spikes/blind-recall/generations.py" },
  { path = "spikes/blind-recall/test_generations.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-73.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#cited-answers).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/cited-answers.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-73-04. Compare bare and structured inputs under identical instructions and test constrained prose separately. Retain each raw response before scoring. Reproduce per-provider scores, with omissions, mismatches, timing and byte counts.

## Verification

~~~sh
hence query explain ready-generations development/epics/epic-73-cited-answers/epic-73-cited-answers.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_generations.py' -v
~~~

## Result

No measurements recorded yet.
