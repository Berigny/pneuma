# E78-T02 · Resolve the scope of an intervening act

## Record

```record
trace = "ticket-walk/0"
subject = "task:scope"
context = "epic-78"
goal = "Owner request of 2026-12-29. Resolve the scope of an intervening act."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-78-02"
says = "Compare grounded objections and handling instructions against the frozen reader while preserving exact cited answers and unresolved objections."
artifacts = [
  { path = "spikes/blind-recall/goal-evaluation.md" },
  { path = "spikes/blind-recall/goal_scope.py" },
  { path = "spikes/blind-recall/goal_stress.py" },
  { path = "spikes/blind-recall/test_goal_scope.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-78.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#goal-evaluation).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/goal-evaluation.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-78-02. Compare grounded objections and handling instructions against the frozen reader while preserving exact cited answers and unresolved objections.

## Verification

~~~sh
hence query explain ready-scope development/epics/epic-78-goal-evaluation/epic-78-goal-evaluation.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_goal_scope.py' -v
~~~

## Result

No measurements recorded yet.
