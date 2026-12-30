# E82-T05 · Guided first record and the empty state

## Record

```record
trace = "ticket-walk/0"
subject = "task:guided-first-record"
context = "epic-82"
goal = "Owner request of 2026-12-29. The empty state and guided first record teach source links, the records drawer and identity, ending in a real captured turn."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-73-05"
says = "The empty state and the guided first record teach underlined source links, the records drawer and identity, and a sample prompt leads to a real captured turn."
artifacts = [
  { path = "spikes/local-http-api/public/onboarding.js" },
  { path = "spikes/local-http-api/public/index.html" },
  { path = "spikes/local-http-api/public/app.js" },
  { path = "spikes/local-http-api/node/test/onboarding.test.js" },
  { path = "spikes/local-http-api/node/test/ui.test.js" }
]
checks = [{ command = "cd spikes/local-http-api/node && npm test", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** the wizard's guided-first-record step and the main empty state. **Depends on** none. The prototype landed with E82-T02's experiment on 2026-12-29. The identity it teaches is the persistent identity core of E83-T01 once that lands, so the tour explains that the same self continues across providers.

## Tasks

1. Explain underlined source links, the records drawer and identity in the wizard's last step.
2. Offer a sample prompt that fills the composer and leads to a real captured turn when sent.
3. Keep the main empty state consistent with that teaching, and let the tour be reopened from settings.
4. Keep the distinction between shared wording as a reading aid and evidence.

## Acceptance criteria

- [ ] RULE-82-05. The empty state and the guided first record teach underlined source links, the records drawer and identity, and a sample prompt leads to a real captured turn.

## Verification

~~~sh
hence query explain ready-guided-first-record development/epics/epic-82-onboarding-setup/epic-82-onboarding-setup.spl
cd spikes/local-http-api/node && npm test
~~~

## Result

In the spike, unclosed. The wizard's fourth step teaches the three reading aids and its sample prompt fills the composer; `Setup & recovery ↗` reopens the tour from settings. The jsdom click-through checks completion and the filled composer, and the live browser run confirmed the same. No CI captures are claimed.
