# Finding 03 · Risk 7 retires only with the content canary

- **Kind** Fact from the plan's risk register and work list.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E17-T02, RULE-17-04 and CLAIM-17-02.

## What was checked

- Risk 7 in [foundation 7.3](../../../../docs/foundation.md#73-risk-register).
- F11.2a in [foundation-steps.json](../../../../docs/foundation-steps.json), and F5.2 there.
- The erasure canary of [E08-T03](../../epic-08-erasure-and-recovery/tickets/E08-T03-erasure-canary.md).

## What was found

| Source | What it says |
|---|---|
| Risk 7, foundation 7.3 | Content leaks into what cannot be erased, or a copy survives erasure. Retired in F0, F5.2 and F11.2a. Amend if: none, canary. |
| Risk 7, its evidence | Design 7's use facts and design 9's reasons must hold no content. The store's log is append-only. The same bytes can arrive as several records. |
| F5.2, the erasure canary | After an erasure, no vault file holds the canary text, and every hit of the record's id, hash or blob id lies in a class the tombstone lists. |
| F11.2a, the content canary | Canary texts planted in prompts, replies, tool inputs and outputs and pastes in every scenario. Zero hits in the log, events, reasons, run reports, errors and exports. |

## Consequence

The store's log is append-only, so content that leaks into it cannot be erased later. The erasure canary covers what one erasure leaves behind. The content canary covers what every scenario writes where nothing is erased. Risk 7 has no amendment, so a hit is a defect to fix, and CLAIM-17-02 holds only with zero hits.
