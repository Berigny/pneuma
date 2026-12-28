# E74-T03 · Write an independent challenge for subject separation

## Record

```record
trace = "ticket-walk/0"
subject = "task:histories"
context = "epic-74"
goal = "Owner request of 2026-12-29. Write an independent challenge for subject separation."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-74-03"
says = "Supply new synthetic histories with exact keys for delayed facts, quantity spellings and adversarial objections. Withhold the prompts until the reader and run protocol are frozen."
artifacts = [
  { path = "spikes/blind-recall/scoped-objections.md" },
  { path = "spikes/blind-recall/scope_panel.py" },
  { path = "spikes/blind-recall/test_scope_panel.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-74.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#scoped-objections).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/scoped-objections.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-74-03. Supply new synthetic histories with exact keys for delayed facts, quantity spellings and adversarial objections. Withhold the prompts until the reader and run protocol are frozen.

## Verification

~~~sh
hence query explain ready-histories development/epics/epic-74-scoped-objections/epic-74-scoped-objections.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_scope_panel.py' -v
~~~

## Result

No measurements recorded yet.
