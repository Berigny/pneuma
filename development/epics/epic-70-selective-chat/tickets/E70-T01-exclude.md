# E70-T01 · Check relevance at each subject boundary

## Record

```record
trace = "ticket-walk/0"
subject = "task:exclude"
context = "epic-70"
goal = "Owner request of 2026-12-28. Check relevance at each subject boundary."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-01"
says = "Use the existing constraint and adaptation passes to justify exclusions, covering safe narration, unrelated fields, missing qualifiers and dangerous exceptions. Preserve uncertain and adverse evidence at every depth."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/findings/01-exclude.md" },
  { path = "spikes/blind-recall/selective-chat.md" },
  { path = "spikes/blind-recall/relevance.py" },
  { path = "spikes/blind-recall/test_relevance.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#selective-chat).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/selective-chat.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/01-exclude.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [ ] RULE-70-01. Use the existing constraint and adaptation passes to justify exclusions, covering safe narration, unrelated fields, missing qualifiers and dangerous exceptions. Preserve uncertain and adverse evidence at every depth.

## Verification

```sh
hence query explain ready-exclude development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_relevance.py' -v
```

## Result

No measurements recorded yet.
