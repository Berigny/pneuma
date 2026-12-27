# E68-T03 · Compare direct visits with a scoped index

## Record

```record
trace = "ticket-walk/0"
subject = "task:directory"
context = "epic-68"
goal = "Owner request of 2026-12-27. Compare direct visits with a scoped index."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-68-03"
says = "Look up all relevant visits at each depth by direct inspection and by indexed scope, path, pass and position. Retain ancestor and global cautions, preserve order and measure build, space and repeated lookup at 50000 visits."
artifacts = [
  { path = "development/epics/epic-68-assertion-walk/findings/03-directory.md" },
  { path = "spikes/blind-recall/subject-trials.md" },
  { path = "spikes/blind-recall/visit_index.py" },
  { path = "spikes/blind-recall/test_visit_index.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-68.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/03-directory.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [ ] RULE-68-03. Look up all relevant visits at each depth by direct inspection and by indexed scope, path, pass and position. Retain ancestor and global cautions, preserve order and measure build, space and repeated lookup at 50000 visits.

## Verification

```sh
hence query explain ready-directory development/epics/epic-68-assertion-walk/epic-68-assertion-walk.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_visit_index.py' -v
```

## Result

No measurements recorded yet.
