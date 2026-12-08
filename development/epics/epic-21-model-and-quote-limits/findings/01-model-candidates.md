# Finding 01 · Two candidate models, compared first on synthetic text

- **Kind** Fact from the design and the plan.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E21-T01, E21-T03, RULE-21-02 and CLAIM-21-01.

## What was checked

- Item 3 in [design 12](../../../../docs/design.md#still-to-decide), and [the similarity half](../../../../docs/design.md#the-similarity-half) in design 7.
- Step F6.4 in [foundation-steps.json](../../../../docs/foundation-steps.json), and the similarity row of [foundation 11](../../../../docs/foundation.md#11-deferred).
- [Sizes](../../../../docs/design.md#sizes) in design 10, and the model-size risk in [design 11](../../../../docs/design.md#11-risks).

## What was found

| Point | What the docs say |
|---|---|
| The candidates | Two, named in design 12 item 3: the lead candidate and a second. This plan names them only by their place in that item. |
| What to compare | Build time, query time, added size, the inferred floor, and identical lists across two runs on one machine; and whether an 8-bit form will do. |
| Done in the foundation | F6.4 compares both on synthetic text, outside the workspace, and leaves the floor and the 0.01 step open. If the models' files cannot be fetched, its note says so. |
| Size | About 470 MB at 32-bit, perhaps 120 MB in an 8-bit form, not measured (design 10). |
| Never evidence | Similarity results are labelled inferred and change no record, place or grade (design 7, MVP o). |

## Consequence

The choice needs Mac timings and the owner's approved text, so it is made here, after F6.4. [E21-T01](../tickets/E21-T01-model-comparison.md) records each candidate's measures and whether an 8-bit form gives the same lists. The owner picks at [E21-T04](../tickets/E21-T04-model-and-limits-record.md).
