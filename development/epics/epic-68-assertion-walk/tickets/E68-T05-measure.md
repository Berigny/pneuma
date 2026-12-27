# E68-T05 · Compare matched answers and refusals

## Record

```record
trace = "ticket-walk/0"
subject = "task:measure"
context = "epic-68"
goal = "Owner request of 2026-12-27. Compare matched answers and refusals."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-68-05"
says = "Compare the earlier checker, a flat check, nested walks and indexed walks on identical questions and candidate IDs. Count cited answers, losses, unsupported releases, hidden objections and lookup parity. Disclose coverage limits."
artifacts = [
  { path = "spikes/blind-recall/support.py" },
  { path = "spikes/blind-recall/phrasing.py" },
  { path = "spikes/blind-recall/lens_rules.py" },
  { path = "spikes/blind-recall/visit_index.py" },
  { path = "spikes/blind-recall/wording_panel.py" },
  { path = "spikes/blind-recall/live_chain.py" },
  { path = "development/epics/epic-68-assertion-walk/findings/05-measure.md" },
  { path = "spikes/blind-recall/subject-trials.md" },
  { path = "spikes/blind-recall/walk_trial.py" },
  { path = "spikes/blind-recall/test_walk_trial.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-68.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/05-measure.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [ ] RULE-68-05. Compare the earlier checker, a flat check, nested walks and indexed walks on identical questions and candidate IDs. Count cited answers, losses, unsupported releases, hidden objections and lookup parity. Disclose coverage limits.

## Verification

```sh
hence query explain ready-measure development/epics/epic-68-assertion-walk/epic-68-assertion-walk.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_walk_trial.py' -v
```

## Result

No measurements recorded yet.
