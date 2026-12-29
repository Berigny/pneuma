# E81-T04 · Evaluate independent roles and source proposals

## Record

```record
trace = "ticket-walk/0"
subject = "task:replay"
context = "epic-81"
goal = "Owner request of 2026-12-30. Evaluate independent roles and source proposals."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-81-04"
says = "Test independent role questions and permutations with adversarial source choices while preserving direct delivery."
artifacts = [
  { path = "spikes/blind-recall/recount-continuity.md" },
  { path = "spikes/blind-recall/role_panel.py" },
  { path = "spikes/blind-recall/test_role_panel.py" },
  { path = "spikes/blind-recall/role_replay.py" },
  { path = "spikes/blind-recall/test_role_replay.py" },
  { path = "spikes/blind-recall/role_challenge.py" },
  { path = "spikes/blind-recall/test_role_challenge.py" },
  { path = "spikes/blind-recall/role_holdout.py" },
  { path = "spikes/blind-recall/test_role_holdout.py" },
  { path = "development/epics/epic-81-recount-continuity/findings/01-measurements.md" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_role_*.py'", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/role_replay.py OUTSIDE/guarded.json --previous E80_ARCHIVE", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-81.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#recount-continuity).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/recount-continuity.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-81-04. Test independent role questions and permutations with adversarial source choices while preserving direct delivery.

## Verification

~~~sh
hence query explain ready-replay development/epics/epic-81-recount-continuity/epic-81-recount-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_role_replay.py' -v
~~~

## Result

The first two fresh comparisons returned 1/20 and 0/16. The third returned 5/16. All required holds were preserved. Order and nomination checks found no change in cited source or decision. See the [local measurements](../findings/01-measurements.md).
