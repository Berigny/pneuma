# E70-T03 · Author extended histories without reader access

## Record

```record
trace = "ticket-walk/0"
subject = "task:histories"
context = "epic-70"
goal = "Owner request of 2026-12-28. Author extended histories without reader access."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-03"
says = "Create two independent synthetic chat sessions with rare targets, distractors, corrections, missing scope, indirect wording and required silence. Check chronology, key separation and exact source offsets."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/findings/03-histories.md" },
  { path = "spikes/blind-recall/selective-chat.md" },
  { path = "spikes/blind-recall/long_panel.py" },
  { path = "spikes/blind-recall/test_long_panel.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#selective-chat).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/selective-chat.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/03-histories.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [ ] RULE-70-03. Create two independent synthetic chat sessions with rare targets, distractors, corrections, missing scope, indirect wording and required silence. Check chronology, key separation and exact source offsets.

## Verification

```sh
hence query explain ready-histories development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_long_panel.py' -v
```

## Result

No measurements recorded yet.
