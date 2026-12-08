# Finding 01 · Which capture paths ship depends on phase 0 tests

- **Kind** Fact from the design and the decisions log.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E26-T01 to E26-T04, RULE-26-01 to RULE-26-04 and CLAIM-26-01.

## What was checked

- [Copy per client](../../../../docs/design.md#copy-per-client) and [Write tools](../../../../docs/design.md#write-tools) in design 6.
- [First slice](../../../../docs/design.md#first-slice) and [MVP checks](../../../../docs/design.md#mvp-checks) in design 10.
- [decisions.md, 2026-12-05](../../../../docs/decisions.md#2026-12-05), D4.
- "Client adapters, hooks, capture-card hosts, per-client taint signals" in [foundation 11](../../../../docs/foundation.md#11-deferred).

## What was found

| Path | What the docs say |
|---|---|
| Claude Code | Plugin hooks: prompt, displayed text (witness), tool use, Stop's message, model. Opt in per project. Listed for the first slice. |
| Desktop sessions on the computer | The same plugin; cloud-run chats are reported as not captured. First slice, if its spike passes. |
| Desktop chat (local server) | A capture card, else paste. First slice; cards if their phase 0 test passes. |
| claude.ai, ChatGPT | The paste box and hotkey in the first slice; import in phase 2. |
| Pastes | Written at once as "saved, not yet in recall", with what would match them for that client. Another paste never matches one (D4). |
| Hooks | MVP (h): hooks add no model output. Hook input is labelled unauthenticated (design 6). |

## Consequence

Design 6 lists the Claude Code plugin for the first slice outright, but RULE-26-01 still asks for its phase 0 pass. Each path ships only on E19's recorded pass and the owner's choice at E19-T05. Otherwise its ticket records it as not shipped, with that evidence, and completes.
