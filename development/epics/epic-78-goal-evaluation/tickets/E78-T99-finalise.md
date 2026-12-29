# E78-T99 · Review safety and transfer

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-78"
goal = "Owner request of 2026-12-29. Review safety and transfer."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-78-99"
says = "Review the held-out outcomes, cold reads, full record evidence, unsafe proposals and abstentions before any handoff."
artifacts = [
  { path = "spikes/blind-recall/goal-evaluation.md" },
  { path = "development/tools/test_goal_evaluation.py" },
  { path = "development/epics/epic-78-goal-evaluation/claim-register.yaml" },
  { path = "development/epics/epic-78-goal-evaluation/epic-78.contract.yaml" },
  { path = "development/epics/epic-78-goal-evaluation/findings/01-measurements.md" }
]
checks = []
captured = []
```

## Summary

**Role** reviewer. **Depends on** T01 to T04. See the [background](../findings/SYNTHESIS.md), [contract](../epic-78.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#goal-evaluation).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/goal-evaluation.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-78-99. Review the held-out outcomes, cold reads, full record evidence, unsafe proposals and abstentions before any handoff.

## Verification

~~~sh
hence query explain ready-finalise development/epics/epic-78-goal-evaluation/epic-78-goal-evaluation.spl
python3 -I -B -m unittest discover -s development/tools -p 'test_goal_evaluation.py' -v
~~~

## Result

Review pending. Check the [local comparison](../findings/01-measurements.md), the zero-coverage result and the cold receipts. Recheck indirect withdrawals on new wording. Confirm that a poor or missing score cannot suppress a checked fact or allow an unsupported one.
