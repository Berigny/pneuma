# E73-T01 · Bind direct and structured answers to an exact source

## Record

```record
trace = "ticket-walk/0"
subject = "task:delivery"
context = "epic-73"
goal = "Owner request of 2026-12-28. Bind direct and structured answers to an exact source."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-73-01"
says = "Return the verified literal, subject, attribute, scope and exact evidence span from the eligible live prompt. Withhold on gaps, conflicts and missing authority."
artifacts = [
  { path = "spikes/blind-recall/cited-answers.md" },
  { path = "spikes/blind-recall/delivery.py" },
  { path = "spikes/blind-recall/test_delivery.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-73.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#cited-answers).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/cited-answers.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-73-01. Return the verified literal, subject, attribute, scope and exact evidence span from the eligible live prompt. Withhold on gaps, conflicts and missing authority.

## Verification

~~~sh
hence query explain ready-delivery development/epics/epic-73-cited-answers/epic-73-cited-answers.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_delivery.py' -v
~~~

## Result

No measurements recorded yet.
