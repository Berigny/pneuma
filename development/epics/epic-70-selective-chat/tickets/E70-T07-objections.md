# E70-T07 · Recheck objections across fields

## Record

```record
trace = "ticket-walk/0"
subject = "task:objections"
context = "epic-70"
goal = "Independent review of E70-T99 on 2026-12-28 found two missed objections. Recheck objections across fields."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-07"
says = "Withhold when a different field could contradict a proposed answer. Test the reported indirect denial and correction, omitted qualifiers, alternative wording and citation limits. Repeat both panels and the local chat comparison."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/findings/07-objections.md" },
  { path = "spikes/blind-recall/chat_decision.py" },
  { path = "spikes/blind-recall/test_chat_decision.py" },
  { path = "spikes/blind-recall/chat_run.py" },
  { path = "spikes/blind-recall/test_chat_run.py" },
  { path = "spikes/local-http-api/node/selective.mjs" },
  { path = "development/tools/test_selective_chat.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** E70-T05 and E70-T06. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml) and [first measurements](../findings/06-chat.md).

## Tasks

Retain the first measurements. Reproduce both independent examples against complete and selective checking. Check possible objections before losing other fields or restricting citations. Record losses and a fresh [replay](../findings/07-objections.md).

## Acceptance criteria

- [ ] RULE-70-07. Withhold when a different field could contradict a proposed answer. Test the reported indirect denial and correction, omitted qualifiers, alternative wording and citation limits. Repeat both panels and the local chat comparison.

## Verification

~~~sh
hence query explain ready-objections development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_chat*.py' -v
~~~

## Result

No measurements recorded yet.
