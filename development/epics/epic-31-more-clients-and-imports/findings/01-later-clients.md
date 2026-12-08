# Finding 01 · Phase 2 widens capture to more clients and imports

- **Kind** Fact from the design's copy table and its phase list.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E31-T01, E31-T02, RULE-31-01 to RULE-31-03 and CLAIM-31-01.

## What was checked

- [Design 6, copy per client](../../../../docs/design.md#copy-per-client): how each client copies, and when it ships.
- [Design 10, later phases](../../../../docs/design.md#later-phases): the phase 2 list.
- [Foundation 11](../../../../docs/foundation.md#11-deferred): client adapters and per-client taint signals wait for real clients.
- [AGENTS.md, Data](../../../../AGENTS.md#data): synthetic data only.

## What was found

| Client or import | What the design says |
|---|---|
| Codex CLI, Cursor | Stop or response hooks, by turn or generation id, with the transcript as witness. Phase 2. |
| Gemini CLI | The copy table lists it with LM Studio and Open WebUI: paste, import, filter or hook, untested, with paste in the first slice and the others later. Design 10 names it in phase 2. |
| claude.ai, ChatGPT | Paste box and hotkey in the first slice. Import in phase 2, with alternate versions as siblings. |
| Desktop on a third-party provider | Import the session audit log. Phase 2. |
| Pastes | Kept at once as saved, not yet in recall. For claude.ai and ChatGPT, an import is what matches one. Another paste never does. |
| What is confirmed | Claude Code is documented, Codex is confirmed in source, and the others are unconfirmed. |

Only Claude Code's hooks are documented, so each other client needs its own test before it ships. Per-client taint signals come from those tests (foundation 11). Nothing here has run yet.

## Consequence

E31-T01 adds each client as its own capture path, starting with those whose hooks are confirmed. E31-T02 adds the imports, each labelled by source and matched only by another capture path. [E31-T01](../tickets/E31-T01-more-client-hooks.md) · [E31-T02](../tickets/E31-T02-imports.md)
