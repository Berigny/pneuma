# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Gate C's numbers and CER's times are from Linux only](01-mac-timings.md) | Open: no Mac timings | E20-T01 and E20-T02 time the flushes and gate C on the Mac. |
| [02 · The idle-pass settings are starting values until measured](02-idle-settings.md) | Open: settings are starting values | E20-T03 measures the idle pass, and E20-T04 proposes the settings to the owner. |

## Resolution order

1. Accept E18-T99 and assert the handoff. Assert each foundation handoff as its epic is accepted.
2. Measure the flush cost once Epic 07 is accepted. [E20-T01](../tickets/E20-T01-flush-cost.md)
3. Run the timing binaries once Epic 09 is accepted. [E20-T02](../tickets/E20-T02-mac-timings.md)
4. Measure the idle pass once Epic 16 is accepted. [E20-T03](../tickets/E20-T03-idle-pass-spike.md)
5. Propose the settings, and record the owner's decision. [E20-T04](../tickets/E20-T04-idle-settings.md)
6. Review the claims and hand off. [E20-T99](../tickets/E20-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Design 12 item 9, the idle-pass settings | The owner | An entry in `docs/decisions.md` that cites the Mac measures |
| Question 25: if full flushes cost too much on a Mac, change `pneuma-store` through a ticket instead, keeping its bytes | The owner | An entry in `docs/decisions.md` that cites E20-T01's numbers |
| A gate C limit missed on the Mac: which amendment | The owner | An amendment in `docs/decisions.md`, beside gate C's record |
