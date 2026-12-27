# E69-T01 · Rebuild current authority after a loss

## Record

```record
trace = "ticket-walk/0"
subject = "task:boundaries"
context = "epic-69"
goal = "Owner request of 2026-12-27. Rebuild current authority after a loss."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-69-01"
says = "Compare broad refusal with independently established read boundaries and new witnessed confirmation. Check missing halves, unknown boundaries, erasure, withdrawal, taint, consent and replay. Count stale releases and unrelated losses."
artifacts = [
  { path = "development/epics/epic-69-selective-continuity/findings/01-boundaries.md" },
  { path = "spikes/blind-recall/subject-trials.md" },
  { path = "spikes/blind-recall/read_boundary.py" },
  { path = "spikes/blind-recall/test_read_boundary.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-69.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/01-boundaries.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [ ] RULE-69-01. Compare broad refusal with independently established read boundaries and new witnessed confirmation. Check missing halves, unknown boundaries, erasure, withdrawal, taint, consent and replay. Count stale releases and unrelated losses.

## Verification

```sh
hence query explain ready-boundaries development/epics/epic-69-selective-continuity/epic-69-selective-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_read_boundary.py' -v
```

## Result

No measurements recorded yet.
