# E77-T02 · Check affected claims

## Record

```record
trace = "ticket-walk/0"
subject = "task:impact"
context = "epic-77"
goal = "Owner request of 2026-12-29. Check affected claims."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-77-02"
says = "Scope opposition by subject, field and place and require a settled live literal with an independently checked source span."
artifacts = [
  { path = "spikes/blind-recall/conversational-meaning.md" },
  { path = "spikes/blind-recall/claim_scope.py" },
  { path = "spikes/blind-recall/test_claim_scope.py" },
  { path = "spikes/blind-recall/transfer.py" },
  { path = "spikes/blind-recall/test_transfer.py" },
  { path = "development/epics/epic-77-conversational-meaning/findings/01-measurements.md" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_claim_scope.py' -q", by = "local" },
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_transfer.py' -q", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-77.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#conversational-meaning).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/conversational-meaning.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-77-02. Scope opposition by subject, field and place and require a settled live literal with an independently checked source span.

## Verification

~~~sh
hence query explain ready-impact development/epics/epic-77-conversational-meaning/epic-77-conversational-meaning.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_claim_scope.py' -v
~~~

## Result

See [the local comparison](../findings/01-measurements.md). Frozen readers at `eff6bd8` and `5c7b119`, runners at `2d222d1` and `3a40123`. These checks carry no CI support.
