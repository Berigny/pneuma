# E68-T04 · Author an independent interpretation panel

## Record

```record
trace = "ticket-walk/0"
subject = "task:panel"
context = "epic-68"
goal = "Owner request of 2026-12-27. Author an independent interpretation panel."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-68-04"
says = "Prepare new positive, negative, correction, rare and nested wording controls with source IDs and expected spans isolated from inputs. Include distracting siblings and objections outside retrieval. Validate denominators and citation keys."
artifacts = [
  { path = "development/epics/epic-68-assertion-walk/findings/04-panel.md" },
  { path = "spikes/blind-recall/subject-trials.md" },
  { path = "spikes/blind-recall/wording_panel.py" },
  { path = "spikes/blind-recall/test_wording_panel.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-68.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/04-panel.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [ ] RULE-68-04. Prepare new positive, negative, correction, rare and nested wording controls with source IDs and expected spans isolated from inputs. Include distracting siblings and objections outside retrieval. Validate denominators and citation keys.

## Verification

```sh
hence query explain ready-panel development/epics/epic-68-assertion-walk/epic-68-assertion-walk.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_wording_panel.py' -v
```

## Result

No measurements recorded yet.
