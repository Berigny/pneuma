# Finding 01 · A relay may bring the first hosted part

- **Kind** Fact from the design's write tools and the accounts plan.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E37-T01, E37-T02, RULE-37-01 to RULE-37-03 and CLAIM-37-01.

## What was checked

- [Design 6, write tools](../../../../docs/design.md#write-tools): `/capture-mode`, `capture_answer` and `card_shown`.
- [Design 6, copy per client](../../../../docs/design.md#copy-per-client): what claude.ai and ChatGPT have before the relay.
- [Design 10, later phases](../../../../docs/design.md#later-phases) and [design 11](../../../../docs/design.md#11-risks).
- [auth.md, Short answer](../../../../docs/auth.md#short-answer): a hosted relay brings accounts.

## What was found

| Part | What the documents say |
|---|---|
| Phase | Phase 4 adds a relay for capture cards in claude.ai and ChatGPT. Until then they have the paste box, the hotkey and, from phase 2, import. |
| Witness | The card renders the text the host passed it and sends its hash through the app-only `card_shown`. A match is the witness. Without a hash, the record stays collapsed. |
| Session | When the session id resolves to a logged setting, the card reaches thin once its witness arrives. Otherwise it stays collapsed with `why_not: session-unknown`. The relayed id adds links, never truth. |
| Accounts | Accounts arrive with the first hosted part: phase 5 sync, or the phase 4 relay if it is hosted. |
| Network | The first build makes no network calls (MVP check (f)). |
| Risks | Capture cards may fail the restatement eval, and unless the host passes its own ids, a card's links depend on a session id the model relays. |

The design does not say how the relay reaches the vault or whether it is hosted. Both are for E37-T01 and the owner. Nothing here has run yet.

## Consequence

E37-T01 designs the relay and puts hosting to the owner. E37-T02 builds it once `relay-design-approved` is recorded, with relayed cards counted only on their witness. [E37-T01](../tickets/E37-T01-relay-design.md) · [E37-T02](../tickets/E37-T02-relay-build.md)
