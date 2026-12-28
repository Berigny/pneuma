# E74-T04 · Compare the readers and exercise direct chat

## Record

```record
trace = "ticket-walk/0"
subject = "task:comparison"
context = "epic-74"
goal = "Owner request of 2026-12-29. Compare the readers and exercise direct chat."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-74-04"
says = "Replay the original and new panels with a fixed control and separate interventions. Compare full and selective reads, source spans, holds and losses. Use direct cited answers by default and only explicit, checked interpretation in the trial chat."
artifacts = [
  { path = "spikes/blind-recall/scoped-objections.md" },
  { path = "spikes/blind-recall/scope_run.py" },
  { path = "spikes/blind-recall/test_scope_run.py" },
  { path = "spikes/blind-recall/checked_read.py" },
  { path = "spikes/blind-recall/cited_chat.py" },
  { path = "spikes/blind-recall/test_cited_chat.py" },
  { path = "spikes/local-http-api/README.md" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-74.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#scoped-objections).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/scoped-objections.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-74-04. Replay the original and new panels with a fixed control and separate interventions. Compare full and selective reads, source spans, holds and losses. Use direct cited answers by default and only explicit, checked interpretation in the trial chat.

## Verification

~~~sh
hence query explain ready-comparison development/epics/epic-74-scoped-objections/epic-74-scoped-objections.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_scope_run.py' -v
~~~

## Result

No measurements recorded yet.
