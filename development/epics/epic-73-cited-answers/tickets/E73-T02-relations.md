# E73-T02 · Check more relationships before opening bodies

## Record

```record
trace = "ticket-walk/0"
subject = "task:relations"
context = "epic-73"
goal = "Owner request of 2026-12-28. Check more relationships before opening bodies."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-73-02"
says = "Separate explicitly independent objects, components and attributes across domains. Keep plausible aliases, shared values and objections. Show the rule traces and measure omissions by reason."
artifacts = [
  { path = "spikes/blind-recall/cited-answers.md" },
  { path = "spikes/blind-recall/field_links.py" },
  { path = "spikes/blind-recall/test_field_links.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-73.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#cited-answers).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/cited-answers.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-73-02. Separate explicitly independent objects, components and attributes across domains. Keep plausible aliases, shared values and objections. Show the rule traces and measure omissions by reason.

## Verification

~~~sh
hence query explain ready-relations development/epics/epic-73-cited-answers/epic-73-cited-answers.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_field_links.py' -v
~~~

## Result

No measurements recorded yet.
