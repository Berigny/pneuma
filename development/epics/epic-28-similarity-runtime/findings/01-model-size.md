# Finding 01 · The similarity model adds about 470 MB

- **Kind** Fact and risk from the design.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E28-T01 to E28-T03, RULE-28-01 to RULE-28-03 and CLAIM-28-01.

## What was checked

- [Sizes](../../../../docs/design.md#sizes) in design 10, and the similarity risk in [design 11](../../../../docs/design.md#11-risks).
- The similarity row of [foundation 11](../../../../docs/foundation.md#11-deferred).
- [The similarity half](../../../../docs/design.md#the-similarity-half) in design 7.

## What was found

| Point | What the docs say |
|---|---|
| Size | About 470 MB at 32-bit, perhaps 120 MB in an 8-bit form, not measured. |
| Runtime | Not yet sized. |
| Risk | Inferred lists match only on one machine, and the model adds about 470 MB. It can surface near-misses, and its index entries can reveal content. |
| Ready in the foundation | The trait, the test model, hundredths, rebuild and swap, and the F6.4 comparison of the two candidates on synthetic text. |
| Erasure | Removes entries from every index folder. |

## Consequence

The added size is recorded on the Mac at [E28-T01](../tickets/E28-T01-model-runtime.md), beside the form the owner chose at E21-T04. Index entries are erased with their record, as the foundation already does with the test model, so the risk of entries revealing content ends at erasure.
