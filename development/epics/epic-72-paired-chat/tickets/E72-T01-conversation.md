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
checks = [
  { command = "cd spikes/local-http-api/node && PNEUMA_UI_BROWSER=msedge node --test test/*.test.js", by = "local" },
  { command = "node spikes/local-http-api/node/paired-preview.mjs", by = "local" },
  { command = "PNEUMA_CHAT_TRIAL=<local-bridge> python3 -I -B -X utf8 -m unittest discover -s spikes/blind-recall -p 'test_chat_run.py' -v", by = "local" }
]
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

The local suite passed 23 checks including the scripted browser run. Two opt-in tests using external providers stayed off. The browser checked the shared row on screens from 320 to 1,280 pixels, a long answer, reversible scrolling, reduced motion, keyboard access and focus restoration. Manual inspection used the [offline preview](../../../../spikes/local-http-api/README.md#offline-preview). The existing 921-turn synthetic replay ran unchanged against the local Rust bridge. Both checked readers preserved 27 of 30 supported answers, eight rare answers and all 11 required holds. The replay also checks the displayed record IDs and excerpt text. The live page keeps the original endpoints. Related excerpts are navigation aids. No CI captures are claimed.
