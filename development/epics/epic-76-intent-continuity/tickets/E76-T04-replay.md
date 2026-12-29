# E76-T04 · Repeat rare probes and chat

## Record

```record
trace = "ticket-walk/0"
subject = "task:replay"
context = "epic-76"
goal = "Owner request of 2026-12-29. Repeat rare probes and chat."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-76-04"
says = "Reproduce the dated rare cohort and measure cited display and four model contexts across real browser restarts on the frozen scripts."
artifacts = [
  { path = "spikes/blind-recall/intent-continuity.md" },
  { path = "spikes/blind-recall/intent_run.py" },
  { path = "spikes/blind-recall/intent_measure.py" },
  { path = "spikes/blind-recall/test_intent_run.py" },
  { path = "spikes/blind-recall/switch_chat.py" },
  { path = "spikes/blind-recall/crossover.py" },
  { path = "spikes/local-http-api/node/crossover-run.mjs" },
  { path = "spikes/assistant-eval/rare_audit.py" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_intent_run.py' -q", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/assistant-eval/rare_audit.py <archive>/original", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/assistant-eval/paired_report.py <archive>/original", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/intent_run.py <archive> --bridge <trial-bridge> --manifest <local-manifest>", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/intent_run.py <archive> --score", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-76.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#intent-continuity).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/intent-continuity.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-76-04. Reproduce the dated rare cohort and measure cited display and four model contexts across real browser restarts on the frozen scripts.

## Verification

~~~sh
hence query explain ready-replay development/epics/epic-76-intent-continuity/epic-76-intent-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_intent_run.py' -v
~~~

## Result

See [the local comparison](../findings/01-measurements.md). Frozen reader at `864cfbb`, runner at `cfb1d38`. These checks carry no CI support.
