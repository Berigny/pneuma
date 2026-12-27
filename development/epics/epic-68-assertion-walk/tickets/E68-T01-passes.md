# E68-T01 · Run constraint and adaptation on nested subjects

## Record

```record
trace = "ticket-walk/0"
subject = "task:passes"
context = "epic-68"
goal = "Owner request of 2026-12-27. Run constraint and adaptation on nested subjects."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-68-01"
says = "Derive both foundational passes and the conditional transition passes with the existing rule engine and checked pass map. Show how a child gap, doubt or an unmet transition prevents release. Test replay and bounded depth."
artifacts = [
  { path = "development/epics/epic-68-assertion-walk/findings/01-passes.md" },
  { path = "spikes/blind-recall/subject-trials.md" },
  { path = "spikes/blind-recall/lens_rules.py" },
  { path = "spikes/blind-recall/test_lens_rules.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-68.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/01-passes.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [ ] RULE-68-01. Derive both foundational passes and the conditional transition passes with the existing rule engine and checked pass map. Show how a child gap, doubt or an unmet transition prevents release. Test replay and bounded depth.

## Verification

```sh
hence query explain ready-passes development/epics/epic-68-assertion-walk/epic-68-assertion-walk.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_lens_rules.py' -v
```

## Result

No measurements recorded yet.
