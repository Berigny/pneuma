# Finding 02 · Capture cards may fail the restatement eval

- **Kind** Risk from the design.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E19-T04, E19-T05, RULE-19-03 and CLAIM-19-01.

## What was checked

- "Capture cards" in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes), and the [first slice](../../../../docs/design.md#first-slice).
- [Write tools](../../../../docs/design.md#write-tools) in design 6: `/capture-mode`, `capture_answer` and `card_shown`.
- The first risk in [design 11](../../../../docs/design.md#11-risks).
- The Capture cards row of [foundation 8.1](../../../../docs/foundation.md#81-phase-0-items).

## What was found

| Point | What the docs say |
|---|---|
| When cards ship | In the first slice only if their phase 0 test passes: a local view can call the server, and a restatement eval reaches 95% single-write. Otherwise paste. |
| What a card writes | The model calls `capture_answer` once, with the answer and the chat's session id. The card renders the text the host passed it and sends its hash through `card_shown`; a match is the witness. |
| What a local server sees | Neither the person's prompt nor the host's chat or message ids. Phase 0 records whether hosts pass theirs. |
| The risk | Cards may fail the restatement eval, and cloud-run chats cannot be captured locally. Unless the host passes its own ids, a card's links depend on a session id the model relays. |
| Done in the foundation | Card logic: numbering, Collapsed at write and Thin once its witness arrives (F8.1b). |
| Not said | How the restatement eval is run: its prompts, their number and what counts as a single write. |

## Consequence

Cards ship only with a passing local view and a recorded single-write rate of 95% or more. Below that, Desktop chat falls back to paste, as design 10 says. The design does not define the eval's procedure, so [E19-T04](../tickets/E19-T04-capture-card-tests.md) writes it down before it runs, and the owner accepts it with the result ([E19-T05](../tickets/E19-T05-capture-paths-record.md)).
