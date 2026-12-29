# E77-T04 · Exercise unseen conversations

## Record

```record
trace = "ticket-walk/0"
subject = "task:compare"
context = "epic-77"
goal = "Owner request of 2026-12-29. Exercise unseen conversations."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-77-04"
says = "Test direct cited delivery, required silence and model proposals over freshly authored synthetic chats with real switches and restarts."
artifacts = [
  { path = "spikes/blind-recall/conversational-meaning.md" },
  { path = "spikes/blind-recall/meaning_run.py" },
  { path = "spikes/blind-recall/test_meaning_run.py" },
  { path = "spikes/blind-recall/meaning_panel.py" },
  { path = "spikes/blind-recall/test_meaning_panel.py" },
  { path = "spikes/blind-recall/switch_chat.py" },
  { path = "spikes/blind-recall/crossover.py" },
  { path = "spikes/blind-recall/transfer_panel.py" },
  { path = "spikes/blind-recall/test_transfer_panel.py" },
  { path = "spikes/blind-recall/meaning_diagnosis.py" },
  { path = "development/epics/epic-77-conversational-meaning/findings/01-measurements.md" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_meaning_run.py' -q", by = "local" },
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_meaning_panel.py' -q", by = "local" },
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_transfer_panel.py' -q", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/meaning_run.py <archive> --development", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/meaning_run.py <archive> --bridge <trial-bridge> --manifest <local-manifest>", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/meaning_run.py <archive> --score", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/meaning_diagnosis.py <archive>", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/meaning_run.py <archive>/transfer --development --transfer", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/meaning_run.py <archive>/transfer --bridge <trial-bridge> --manifest <local-manifest> --transfer", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/meaning_run.py <archive>/transfer --score --transfer", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/meaning_diagnosis.py <archive>/transfer --transfer", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-77.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#conversational-meaning).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/conversational-meaning.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-77-04. Test direct cited delivery, required silence and model proposals over freshly authored synthetic chats with real switches and restarts.

## Verification

~~~sh
hence query explain ready-compare development/epics/epic-77-conversational-meaning/epic-77-conversational-meaning.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_meaning_run.py' -v
~~~

## Result

See [the local comparison](../findings/01-measurements.md). Frozen readers at `eff6bd8` and `5c7b119`, runners at `2d222d1` and `3a40123`. These checks carry no CI support.
