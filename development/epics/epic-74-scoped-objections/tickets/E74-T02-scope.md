# E74-T02 · Keep objections within checked subject boundaries

## Record

```record
trace = "ticket-walk/0"
subject = "task:scope"
context = "epic-74"
goal = "Owner request of 2026-12-29. Keep objections within checked subject boundaries."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-74-02"
says = "Only discharge a complete positive assertion when its subject is demonstrably separate. Protect competing values, changed roles, aliases, unresolved language, objections, corrections and missing evidence. Preserve ordered cuts and citation authority."
artifacts = [
  { path = "spikes/blind-recall/scoped-objections.md" },
  { path = "spikes/blind-recall/scoped.py" },
  { path = "spikes/blind-recall/test_scoped.py" },
  { path = "spikes/blind-recall/chat_decision.py" },
  { path = "spikes/blind-recall/delivery.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-74.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#scoped-objections).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/scoped-objections.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-74-02. Only discharge a complete positive assertion when its subject is demonstrably separate. Protect competing values, changed roles, aliases, unresolved language, objections, corrections and missing evidence. Preserve ordered cuts and citation authority.

## Verification

~~~sh
hence query explain ready-scope development/epics/epic-74-scoped-objections/epic-74-scoped-objections.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_scoped.py' -v
~~~

## Result

No measurements recorded yet.
