# Epic 80 · Verified maturation

Persist verified uses and test property interpretation with independent source nominations.

Use the [protocol](../../../spikes/blind-recall/verified-maturation.md). The four engineering tasks can start independently. Use their fixed interfaces for integration. No adoption follows from measurements. See the [background](findings/SYNTHESIS.md), [contract](epic-80.contract.yaml) and [claim register](claim-register.yaml).

| Ticket | Role | Depends on |
|---|---|---|
| [E80-T01 · Persist verified use during capture](tickets/E80-T01-persist.md) | engineer | None |
| [E80-T02 · Interpret the requested property](tickets/E80-T02-properties.md) | engineer | None |
| [E80-T03 · Check sourcesd sources independently](tickets/E80-T03-sources.md) | engineer | None |
| [E80-T04 · Vary source order across providers](tickets/E80-T04-orders.md) | engineer | None |
| [E80-T99 · Review persisted evidence and held-out decisions](tickets/E80-T99-finalise.md) | reviewer | T01 to T04 |

[Local comparison and limitations](findings/01-measurements.md)
