# E73-T06 · Show cited answers in the paired conversation

## Record

```record
trace = "ticket-walk/0"
subject = "task:chat"
context = "epic-73"
goal = "Owner request of 2026-12-28. Show cited answers in the paired conversation."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-73-06"
says = "Use an isolated opt-in chat path with live trial receipts. Deliver exact answers with a record link without calling a model. Give a model only a verified assertion for an explicit interpretation. Withhold before inference when unresolved."
artifacts = [
  { path = "spikes/blind-recall/cited-answers.md" },
  { path = "spikes/blind-recall/cited_chat.py" },
  { path = "spikes/blind-recall/test_cited_chat.py" },
  { path = "spikes/local-http-api/node/cited-chat.mjs" },
  { path = "spikes/local-http-api/public/app.js" },
  { path = "spikes/local-http-api/node/test/ui.test.js" },
  { path = "spikes/local-http-api/README.md" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-73.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#cited-answers).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/cited-answers.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-73-06. Use an isolated opt-in chat path with live trial receipts. Deliver exact answers with a record link without calling a model. Give a model only a verified assertion for an explicit interpretation. Withhold before inference when unresolved.

## Verification

~~~sh
hence query explain ready-chat development/epics/epic-73-cited-answers/epic-73-cited-answers.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_cited_chat.py' -v
~~~

## Result

No measurements recorded yet.
