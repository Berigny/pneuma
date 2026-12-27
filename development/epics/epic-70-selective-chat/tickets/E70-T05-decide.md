# E70-T05 · Compare complete and selective checks

## Record

```record
trace = "ticket-walk/0"
subject = "task:decide"
context = "epic-70"
goal = "Owner request of 2026-12-28. Compare complete and selective checks."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-05"
says = "Use the same evidence and candidate rights for exhaustive and selective checking. Repeat the earlier 48 cases, test the new scripts, count skipped work and overrides, and verify the actual source text before release."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/findings/05-decide.md" },
  { path = "spikes/blind-recall/selective-chat.md" },
  { path = "spikes/blind-recall/chat_decision.py" },
  { path = "spikes/blind-recall/test_chat_decision.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#selective-chat).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/selective-chat.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/05-decide.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [ ] RULE-70-05. Use the same evidence and candidate rights for exhaustive and selective checking. Repeat the earlier 48 cases, test the new scripts, count skipped work and overrides, and verify the actual source text before release.

## Verification

```sh
hence query explain ready-decide development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_chat_decision.py' -v
```

## Result

No measurements recorded yet.
