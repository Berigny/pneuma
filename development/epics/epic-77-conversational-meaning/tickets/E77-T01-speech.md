# E77-T01 · Classify the act before checking support

## Record

```record
trace = "ticket-walk/0"
subject = "task:speech"
context = "epic-77"
goal = "Owner request of 2026-12-29. Classify the act before checking support."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-77-01"
says = "Separate reports, changes, withdrawals, uncertainty, narration and requests while preserving objections inside questions."
artifacts = [
  { path = "spikes/blind-recall/conversational-meaning.md" },
  { path = "spikes/blind-recall/speech.py" },
  { path = "spikes/blind-recall/test_speech.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-77.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#conversational-meaning).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/conversational-meaning.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-77-01. Separate reports, changes, withdrawals, uncertainty, narration and requests while preserving objections inside questions.

## Verification

~~~sh
hence query explain ready-speech development/epics/epic-77-conversational-meaning/epic-77-conversational-meaning.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_speech.py' -v
~~~

## Result

No measurements recorded yet.
