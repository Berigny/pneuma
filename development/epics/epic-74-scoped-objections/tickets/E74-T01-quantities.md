# E74-T01 · Check bounded quantities without changing the quote

## Record

```record
trace = "ticket-walk/0"
subject = "task:quantities"
context = "epic-74"
goal = "Owner request of 2026-12-29. Check bounded quantities without changing the quote."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-74-01"
says = "Recognise bounded whole numbers with explicit units and compatible property types. Preserve exact character spans and wording. Reject malformed units, extra clauses, hedges and unsupported forms."
artifacts = [
  { path = "spikes/blind-recall/scoped-objections.md" },
  { path = "spikes/blind-recall/quantities.py" },
  { path = "spikes/blind-recall/test_quantities.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-74.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#scoped-objections).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/scoped-objections.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-74-01. Recognise bounded whole numbers with explicit units and compatible property types. Preserve exact character spans and wording. Reject malformed units, extra clauses, hedges and unsupported forms.

## Verification

~~~sh
hence query explain ready-quantities development/epics/epic-74-scoped-objections/epic-74-scoped-objections.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_quantities.py' -v
~~~

## Result

No measurements recorded yet.
