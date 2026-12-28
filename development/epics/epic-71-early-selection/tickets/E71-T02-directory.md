# E71-T02 · Route source IDs before reading bodies

## Record

```record
trace = "ticket-walk/0"
subject = "task:directory"
context = "epic-71"
goal = "Owner request of 2026-12-28. Route source IDs before reading bodies."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-71-02"
says = "Keep an immutable sequence of receipt metadata with no source bodies or answers. Preserve unknowns, objections and order. Fail closed on bad cuts, replacements and unavailable rows. Measure selection independently."
artifacts = [
  { path = "development/epics/epic-71-early-selection/findings/02-directory.md" },
  { path = "spikes/blind-recall/early-selection.md" },
  { path = "spikes/blind-recall/routing.py" },
  { path = "spikes/blind-recall/test_routing.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-71.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#early-selection).

## Tasks

Follow the [trial protocol](../../../../spikes/blind-recall/early-selection.md). Use synthetic inputs only. Report losses, limits and local checks in [the finding](../findings/02-directory.md).

## Acceptance criteria

- [ ] RULE-71-02. Keep an immutable sequence of receipt metadata with no source bodies or answers. Preserve unknowns, objections and order. Fail closed on bad cuts, replacements and unavailable rows. Measure selection independently.

## Verification

~~~sh
hence query explain ready-directory development/epics/epic-71-early-selection/epic-71-early-selection.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_routing.py' -v
~~~

## Result

No measurements recorded yet.
