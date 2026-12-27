# E70-T04 · Measure a disposable candidate directory

## Record

```record
trace = "ticket-walk/0"
subject = "task:partition"
context = "epic-70"
goal = "Owner request of 2026-12-28. Measure a disposable candidate directory."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-04"
says = "Build one immutable view for repeated questions. Compare direct inspection with indexed selection, retaining every unknown and same-field objection. Measure build, lookup and revisits, testing invalidation and parity."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/findings/04-partition.md" },
  { path = "spikes/blind-recall/selective-chat.md" },
  { path = "spikes/blind-recall/read_partition.py" },
  { path = "spikes/blind-recall/test_read_partition.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#selective-chat).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/selective-chat.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/04-partition.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [ ] RULE-70-04. Build one immutable view for repeated questions. Compare direct inspection with indexed selection, retaining every unknown and same-field objection. Measure build, lookup and revisits, testing invalidation and parity.

## Verification

```sh
hence query explain ready-partition development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_read_partition.py' -v
```

## Result

No measurements recorded yet.
