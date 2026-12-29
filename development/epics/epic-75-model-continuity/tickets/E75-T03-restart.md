# E75-T03 · Reopen a checked conversation

## Record

```record
trace = "ticket-walk/0"
subject = "task:restart"
context = "epic-75"
goal = "Owner request of 2026-12-29. Reopen a checked conversation."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-75-03"
says = "Reopen the same synthetic vault, verify the ordered source cut and compare four isolated frames on each question."
artifacts = [
  { path = "spikes/blind-recall/model-continuity.md" },
  { path = "spikes/blind-recall/switch_chat.py" },
  { path = "spikes/blind-recall/test_switch_chat.py" },
  { path = "spikes/blind-recall/early_chat.py" },
  { path = "spikes/blind-recall/provider_trial.py" },
  { path = "spikes/blind-recall/generate.mjs" },
  { path = "spikes/local-http-api/node/cited-chat.mjs" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/tests/trial_read.rs" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_switch_chat.py' -q", by = "local" },
  { command = "cargo test --release --locked --features trial-read --manifest-path spikes/local-http-api/Cargo.toml --test trial_read", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-75.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#model-continuity).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/model-continuity.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-75-03. Reopen the same synthetic vault, verify the ordered source cut and compare four isolated frames on each question.

## Verification

~~~sh
hence query explain ready-restart development/epics/epic-75-model-continuity/epic-75-model-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_switch_chat.py' -v
~~~

## Result

See [the local comparison](../findings/01-measurements.md) at `cf7fabc`. The local checks carry no CI support.
