# E81-T02 · Separate requested subjects from reference subjects

## Record

```record
trace = "ticket-walk/0"
subject = "task:roles"
context = "epic-81"
goal = "Owner request of 2026-12-30. Separate requested subjects from reference subjects."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-81-02"
says = "Identify the requested subject, place and property, refusing ambiguous or absent targets and preserving literal citations."
artifacts = [
  { path = "spikes/blind-recall/recount-continuity.md" },
  { path = "spikes/blind-recall/role_read.py" },
  { path = "spikes/blind-recall/test_role_read.py" },
  { path = "spikes/blind-recall/role_context.py" },
  { path = "spikes/blind-recall/role_scope.py" },
  { path = "spikes/blind-recall/role_guard.py" },
  { path = "development/epics/epic-81-recount-continuity/findings/01-measurements.md" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_role_*.py'", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-81.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#recount-continuity).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/recount-continuity.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-81-02. Identify the requested subject, place and property, refusing ambiguous or absent targets and preserving literal citations.

## Verification

~~~sh
hence query explain ready-roles development/epics/epic-81-recount-continuity/epic-81-recount-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_role_*.py'
~~~

## Result

The third reader verified 5/16 fresh positives and held 8/8 required holds. All four fresh interpretation requests were missed. The later overlap check was assessed by replay only. See the [local measurements](../findings/01-measurements.md).
