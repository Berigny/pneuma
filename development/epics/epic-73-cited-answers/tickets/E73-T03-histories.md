# E73-T03 · Author independent questions and objections

## Record

```record
trace = "ticket-walk/0"
subject = "task:histories"
context = "epic-73"
goal = "Owner request of 2026-12-28. Author independent questions and objections."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-73-03"
says = "Freeze two independently authored synthetic histories with rare facts, ambiguous subjects, relationship challenges and keys separate from the reader."
artifacts = [
  { path = "spikes/blind-recall/cited-answers.md" },
  { path = "spikes/blind-recall/independent_panel.py" },
  { path = "spikes/blind-recall/test_independent_panel.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-73.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#cited-answers).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/cited-answers.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-73-03. Freeze two independently authored synthetic histories with rare facts, ambiguous subjects, relationship challenges and keys separate from the reader.

## Verification

~~~sh
hence query explain ready-histories development/epics/epic-73-cited-answers/epic-73-cited-answers.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_independent_panel.py' -v
~~~

## Result

No measurements recorded yet.
