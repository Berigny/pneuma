# Epic 81 · Recount and continuity

Recount past use after flags and clearances, bind subject roles and resume capture across restarts.

Use the [protocol](../../../spikes/blind-recall/recount-continuity.md). The four engineering tasks can start independently. Use their fixed interfaces for integration. See [local measurements and limits](findings/01-measurements.md). No adoption follows from measurements. See the [background](findings/SYNTHESIS.md), [contract](epic-81.contract.yaml) and [claim register](claim-register.yaml).

| Ticket | Role | Depends on |
|---|---|---|
| [E81-T01 · Replay historical uses after taint changes](tickets/E81-T01-recount.md) | engineer | None |
| [E81-T02 · Separate requested subjects from reference subjects](tickets/E81-T02-roles.md) | engineer | None |
| [E81-T03 · Resume a captured session across restarts](tickets/E81-T03-resume.md) | engineer | None |
| [E81-T04 · Evaluate independent roles and source proposals](tickets/E81-T04-replay.md) | engineer | None |
| [E81-T99 · Review recount and continuity limits](tickets/E81-T99-finalise.md) | reviewer | T01 to T04 |
