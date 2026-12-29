# E75-T04 · Exercise chat across three providers

## Record

```record
trace = "ticket-walk/0"
subject = "task:crossover"
context = "epic-75"
goal = "Owner request of 2026-12-29. Exercise chat across three providers."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-75-04"
says = "Switch and restart through the real chat page, check visible replies and citations and retain each generation for paired scoring."
artifacts = [
  { path = "spikes/blind-recall/model-continuity.md" },
  { path = "spikes/blind-recall/crossover.py" },
  { path = "spikes/blind-recall/test_crossover.py" },
  { path = "spikes/local-http-api/node/crossover-run.mjs" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_crossover.py' -q", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/crossover.py <trial-bridge> <local-manifest> <paired>", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/crossover.py --score <paired>", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/crossover.py --live <trial-bridge> <local-manifest> <live>", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/crossover.py --score --live <live>", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-75.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#model-continuity).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/model-continuity.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-75-04. Switch and restart through the real chat page, check visible replies and citations and retain each generation for paired scoring.

## Verification

~~~sh
hence query explain ready-crossover development/epics/epic-75-model-continuity/epic-75-model-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_crossover.py' -v
~~~

## Result

See [the local comparison](../findings/01-measurements.md) at `cf7fabc`. The local checks carry no CI support.
