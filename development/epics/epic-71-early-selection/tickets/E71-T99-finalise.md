# E71-T99 · Independently review the comparison

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-71"
goal = "Owner request of 2026-12-28. Independently review the comparison."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-71-99"
says = "Check the pins, release and omission conditions, sealed evaluation order, body-open counts, raw inference and every disclosed regression before accepting this experiment."
artifacts = [
  { path = "development/tools/test_early_selection.py" },
  { path = "development/epics/epic-71-early-selection/claim-register.yaml" },
  { path = "development/epics/epic-71-early-selection/epic-71.contract.yaml" }
]
checks = []
captured = []
```

## Summary

**Role** reviewer. **Depends on** E71-T01, E71-T02, E71-T03, E71-T04, E71-T05, E71-T06. See the [contract](../epic-71.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#early-selection).

## Tasks

Follow the [trial protocol](../../../../spikes/blind-recall/early-selection.md). Challenge the pinned measurements independently and check the adverse cases before any handoff.

## Acceptance criteria

- [ ] RULE-71-99. Check the pins, release and omission conditions, sealed evaluation order, body-open counts, raw inference and every disclosed regression before accepting this experiment.

## Verification

~~~sh
hence query explain ready-finalise development/epics/epic-71-early-selection/epic-71-early-selection.spl
python3 -I -B -m unittest discover -s development/tools -p 'test_early_selection.py' -v
~~~

## Result

No measurements recorded yet.
