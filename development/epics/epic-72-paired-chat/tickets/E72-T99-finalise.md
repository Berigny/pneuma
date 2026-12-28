# E72-T99 · Review the paired conversation

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-72"
goal = "Owner request of 2026-12-28. Pair each white prompt with its black reply in Pneumeral and let the reader inspect related records in place."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-72-99"
says = "Review narrow and wide layouts, session boundaries and each record link. A displaced pair or a record attributed to the wrong reply overturns the result."
artifacts = [
  { path = "spikes/local-http-api/public/index.html" },
  { path = "spikes/local-http-api/public/styles.css" },
  { path = "spikes/local-http-api/public/app.js" },
  { path = "spikes/local-http-api/node/test/ui.test.js" },
  { path = "spikes/local-http-api/node/paired-preview.mjs" },
  { path = "spikes/local-http-api/README.md" }
]
checks = []
captured = []
```

## Summary

**Role** reviewer. **Depends on** E72-T01. See the [background](../findings/SYNTHESIS.md), [contract](../epic-72.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Review the paired conversation in the existing local HTTP spike. Exercise synthetic turns, different reply lengths, keyboard access, scrolling and session changes. Preserve the distinction between context and evidence.

## Acceptance criteria

- [ ] RULE-72-99. Review narrow and wide layouts, session boundaries and each record link. A displaced pair or a record attributed to the wrong reply overturns the result.

## Verification

~~~sh
hence query explain ready-finalise development/epics/epic-72-paired-chat/epic-72-paired-chat.spl
cd spikes/local-http-api/node && npm test
~~~

## Result

No CI measurement recorded yet.
