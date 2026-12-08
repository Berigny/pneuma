# Finding 02 · The idle-pass settings are starting values until measured

- **Kind** Fact and risk from the design.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E20-T03, E20-T04, RULE-20-03, RULE-20-04 and CLAIM-20-02.

## What was checked

- Item 9 in [design 12](../../../../docs/design.md#still-to-decide).
- The idle-pass risk in [design 11](../../../../docs/design.md#11-risks).
- The spikes on a synthetic 50,000-record vault in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes).
- "The app binary and its ingester process; scheduling by OS idle time; the daily fallback" in [foundation 11](../../../../docs/foundation.md#11-deferred).

## What was found

| Setting | Where it stands |
|---|---|
| Idle time and daily run | Proposed: 15 idle minutes, and daily at a time the person picks. |
| Batch size | A starting value until the phase 0 spike sets it (design 11). |
| Each run's time budget and write cap | Settings in `pneuma-idle` that decide where a run stops, never what an event says (F10.1). |
| The daily fallback | Proposed in design 11, so that steady capture cannot starve the pass. It writes between captures. |
| The turn-close idle timeout for hook turns | A setting (design 6), not a rule input (F8.1a). |

## Consequence

Every setting is a starting value until the Mac measures it. [E20-T03](../tickets/E20-T03-idle-pass-spike.md) measures a batch, a checkpoint, the index rebuild rate, a full recount after a rule-version change and a day's run with a capture every second. [E20-T04](../tickets/E20-T04-idle-settings.md) proposes values that cite those measures, and the owner decides before the first slice schedules the pass.
