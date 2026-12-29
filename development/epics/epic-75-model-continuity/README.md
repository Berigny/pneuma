# Epic 75 · Cross-model continuity

Measure rare recall and continuity across provider changes and a cold application restart with paired memory controls.

Use the [protocol](../../../spikes/blind-recall/model-continuity.md). The four engineering tasks can start independently. Use their fixed interfaces for integration. No adoption follows from measurements. See the [background](findings/SYNTHESIS.md), [contract](epic-75.contract.yaml) and [claim register](claim-register.yaml).

| Ticket | Role | Depends on |
|---|---|---|
| [E75-T01 · Bound rare recovery](tickets/E75-T01-neutral.md) | engineer | None |
| [E75-T02 · Script continuity probes](tickets/E75-T02-histories.md) | engineer | None |
| [E75-T03 · Reopen a checked conversation](tickets/E75-T03-restart.md) | engineer | None |
| [E75-T04 · Exercise chat across three providers](tickets/E75-T04-crossover.md) | engineer | None |
| [E75-T99 · Review continuity evidence](tickets/E75-T99-finalise.md) | reviewer | T01 to T04 |

[Local measurements and limitations](findings/01-measurements.md)
