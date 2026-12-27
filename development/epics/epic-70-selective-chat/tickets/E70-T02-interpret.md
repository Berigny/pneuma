# E70-T02 · Compete on checked interpretations

## Record

```record
trace = "ticket-walk/0"
subject = "task:interpret"
context = "epic-70"
goal = "Owner request of 2026-12-28. Compete on checked interpretations."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-02"
says = "Generate candidate interpretations from the question alone. Check explicit relationships or unambiguous restatement, withhold unresolved alternatives and preserve source spans. Verify that disagreement outside the candidate list still counts."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/findings/02-interpret.md" },
  { path = "spikes/blind-recall/selective-chat.md" },
  { path = "spikes/blind-recall/readings.py" },
  { path = "spikes/blind-recall/test_readings.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#selective-chat).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/selective-chat.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/02-interpret.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [ ] RULE-70-02. Generate candidate interpretations from the question alone. Check explicit relationships or unambiguous restatement, withhold unresolved alternatives and preserve source spans. Verify that disagreement outside the candidate list still counts.

## Verification

```sh
hence query explain ready-interpret development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_readings.py' -v
```

## Result

No measurements recorded yet.
