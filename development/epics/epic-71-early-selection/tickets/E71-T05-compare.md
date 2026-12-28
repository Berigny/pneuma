# E71-T05 · Compare early reads against complete reads

## Record

```record
trace = "ticket-walk/0"
subject = "task:compare"
context = "epic-71"
goal = "Owner request of 2026-12-28. Compare early reads against complete reads."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-71-05"
says = "Check both decision and source parity, count body opens, context bytes, timing and losses on the older and independently authored histories. Keep prior evidence and hold on missing receipts."
artifacts = [
  { path = "development/epics/epic-71-early-selection/findings/05-compare.md" },
  { path = "spikes/blind-recall/early-selection.md" },
  { path = ".github/workflows/ci.yml" },
  { path = "spikes/blind-recall/early_chat.py" },
  { path = "spikes/blind-recall/test_early_chat.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-71.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#early-selection).

## Tasks

Follow the [trial protocol](../../../../spikes/blind-recall/early-selection.md). Use synthetic inputs only. Report losses, limits and local checks in [the finding](../findings/05-compare.md).

## Acceptance criteria

- [ ] RULE-71-05. Check both decision and source parity, count body opens, context bytes, timing and losses on the older and independently authored histories. Keep prior evidence and hold on missing receipts.

## Verification

~~~sh
hence query explain ready-compare development/epics/epic-71-early-selection/epic-71-early-selection.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_early_chat.py' -v
~~~

## Result

No measurements recorded yet.
