# E72-T01 · Pair prompts, replies and records

## Record

```record
trace = "ticket-walk/0"
subject = "task:conversation"
context = "epic-72"
goal = "Owner request of 2026-12-28. Pair each white prompt with its black reply in Pneumeral and let the reader inspect related records in place."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-72-01"
says = "The divider follows scrolling from a wide prompt to a wide reply. One newest-first list keeps each pair aligned. Accessible links show the matching turn’s records as context. The conversation remains usable on a narrow screen and with reduced motion."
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

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-72.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Pair prompts, replies and records in the existing local HTTP spike. Exercise synthetic turns, different reply lengths, keyboard access, scrolling and session changes. Preserve the distinction between context and evidence.

## Acceptance criteria

- [ ] RULE-72-01. The divider follows scrolling from a wide prompt to a wide reply. One newest-first list keeps each pair aligned. Accessible links show the matching turn’s records as context. The conversation remains usable on a narrow screen and with reduced motion.

## Verification

~~~sh
hence query explain ready-conversation development/epics/epic-72-paired-chat/epic-72-paired-chat.spl
cd spikes/local-http-api/node && npm test
~~~

## Result

No CI measurement recorded yet.
