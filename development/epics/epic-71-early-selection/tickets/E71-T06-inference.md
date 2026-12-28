# E71-T06 · Test actual inference with a local provider

## Record

```record
trace = "ticket-walk/0"
subject = "task:inference"
context = "epic-71"
goal = "Owner request of 2026-12-28. Test actual inference with a local provider."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-71-06"
says = "Evaluate a real local model against the frozen scripts with identical response instructions. Score raw and checked outcomes, silence and latency separately and keep model output outside the evidence path."
artifacts = [
  { path = "development/epics/epic-71-early-selection/findings/06-inference.md" },
  { path = "spikes/blind-recall/early-selection.md" },
  { path = "spikes/blind-recall/generate.mjs" },
  { path = "spikes/blind-recall/local_inference.py" },
  { path = "spikes/blind-recall/test_local_inference.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-71.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#early-selection).

## Tasks

Follow the [trial protocol](../../../../spikes/blind-recall/early-selection.md). Use synthetic inputs only. Report losses, limits and local checks in [the finding](../findings/06-inference.md).

## Acceptance criteria

- [ ] RULE-71-06. Evaluate a real local model against the frozen scripts with identical response instructions. Score raw and checked outcomes, silence and latency separately and keep model output outside the evidence path.

## Verification

~~~sh
hence query explain ready-inference development/epics/epic-71-early-selection/epic-71-early-selection.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_local_inference.py' -v
~~~

## Result

No measurements recorded yet.
