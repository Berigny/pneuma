# E71-T01 · Distinguish objects, attachments and attributes

## Record

```record
trace = "ticket-walk/0"
subject = "task:objects"
context = "epic-71"
goal = "Owner request of 2026-12-28. Distinguish objects, attachments and attributes."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-71-01"
says = "Separate only checked independent subjects or attributes. Keep aliases, ambiguous relationships, missing links and same-subject objections. Check both sides of the badge and holder example and multiple domains."
artifacts = [
  { path = "development/epics/epic-71-early-selection/findings/01-objects.md" },
  { path = "spikes/blind-recall/early-selection.md" },
  { path = "spikes/blind-recall/relations.py" },
  { path = "spikes/blind-recall/test_relations.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-71.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#early-selection).

## Tasks

Follow the [trial protocol](../../../../spikes/blind-recall/early-selection.md). Use synthetic inputs only. Report losses, limits and local checks in [the finding](../findings/01-objects.md).

## Acceptance criteria

- [ ] RULE-71-01. Separate only checked independent subjects or attributes. Keep aliases, ambiguous relationships, missing links and same-subject objections. Check both sides of the badge and holder example and multiple domains.

## Verification

~~~sh
hence query explain ready-objects development/epics/epic-71-early-selection/epic-71-early-selection.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_relations.py' -v
~~~

## Result

No measurements recorded yet.
