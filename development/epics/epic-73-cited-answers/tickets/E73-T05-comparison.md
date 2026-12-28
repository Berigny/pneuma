# E73-T05 · Measure source continuity and provider behaviour

## Record

```record
trace = "ticket-walk/0"
subject = "task:comparison"
context = "epic-73"
goal = "Owner request of 2026-12-28. Measure source continuity and provider behaviour."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-73-05"
says = "Compare complete and early reads in the same vault with the prior policy and fresh questions. Verify retained IDs, citations, holds, losses, body counts and individual local generations from two providers."
artifacts = [
  { path = "spikes/blind-recall/cited-answers.md" },
  { path = "spikes/blind-recall/checked_read.py" },
  { path = "spikes/blind-recall/test_checked_read.py" },
  { path = "spikes/blind-recall/provider_trial.py" },
  { path = "spikes/blind-recall/test_provider_trial.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-73.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#cited-answers).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/cited-answers.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-73-05. Compare complete and early reads in the same vault with the prior policy and fresh questions. Verify retained IDs, citations, holds, losses, body counts and individual local generations from two providers.

## Verification

~~~sh
hence query explain ready-comparison development/epics/epic-73-cited-answers/epic-73-cited-answers.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_checked_read.py' -v
~~~

## Result

No measurements recorded yet.
