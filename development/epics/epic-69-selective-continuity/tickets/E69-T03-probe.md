# E69-T03 · Exercise handoff and replay jointly

## Record

```record
trace = "ticket-walk/0"
subject = "task:probe"
context = "epic-69"
goal = "Owner request of 2026-12-27. Exercise handoff and replay jointly."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-69-03"
says = "Exercise the two controls together against plain and broad refusal baselines. Compare identical visible histories after loss. Count current support, collateral losses, stale quotations and any evidence presented on refusal."
artifacts = [
  { path = "spikes/blind-recall/live_chain.py" },
  { path = "spikes/blind-recall/read_boundary.py" },
  { path = "development/epics/epic-69-selective-continuity/findings/03-probe.md" },
  { path = "spikes/blind-recall/subject-trials.md" },
  { path = "spikes/blind-recall/continuity_trial.py" },
  { path = "spikes/blind-recall/test_continuity_trial.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-69.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/03-probe.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [ ] RULE-69-03. Exercise the two controls together against plain and broad refusal baselines. Compare identical visible histories after loss. Count current support, collateral losses, stale quotations and any evidence presented on refusal.

## Verification

```sh
hence query explain ready-probe development/epics/epic-69-selective-continuity/epic-69-selective-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_continuity_trial.py' -v
```

## Result

No measurements recorded yet.
