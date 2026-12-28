# E71-T04 · Author independent unfamiliar histories

## Record

```record
trace = "ticket-walk/0"
subject = "task:histories"
context = "epic-71"
goal = "Owner request of 2026-12-28. Author independent unfamiliar histories."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-71-04"
says = "Create longer synthetic conversations and separate answer keys without seeing reader changes. Include rare, conflicting, indirect, unanswerable and related-object probes with exact earlier sources."
artifacts = [
  { path = "development/epics/epic-71-early-selection/findings/04-histories.md" },
  { path = "spikes/blind-recall/early-selection.md" },
  { path = "spikes/blind-recall/fresh_panel.py" },
  { path = "spikes/blind-recall/test_fresh_panel.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-71.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#early-selection).

## Tasks

Follow the [trial protocol](../../../../spikes/blind-recall/early-selection.md). Use synthetic inputs only. Report losses, limits and local checks in [the finding](../findings/04-histories.md).

## Acceptance criteria

- [ ] RULE-71-04. Create longer synthetic conversations and separate answer keys without seeing reader changes. Include rare, conflicting, indirect, unanswerable and related-object probes with exact earlier sources.

## Verification

~~~sh
hence query explain ready-histories development/epics/epic-71-early-selection/epic-71-early-selection.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_fresh_panel.py' -v
~~~

## Result

No measurements recorded yet.
