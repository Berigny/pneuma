# Epic 83 · Persistent identity core

Give the assistant a self that lives in the evidence store rather than in any model: a signed identity record with a stable instance UUID, values and operating principles, and long-term memory anchors, replayed and recovered like any other record.

The [signed identity records](tickets/E83-T01-signed-identity-records.md) need the owner's decision on a new record kind and a design amendment; the spike may prototype the shape without changing shipped kinds. [Memory anchors](tickets/E83-T02-memory-anchors.md) follow Epic 59's source rules and the grade and withdrawal machinery. [Restore and portability](tickets/E83-T03-identity-restore.md) reuse the recovery key and Epic 53's sealed exchange. The [review](tickets/E83-T99-finalise.md) checks the whole core against Epic 85's continuity scenarios.

[Background](findings/SYNTHESIS.md) · [Contract](epic-83.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-83-identity-core.spl)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E83-T01 · Signed identity records with an instance UUID](tickets/E83-T01-signed-identity-records.md) | engineer | Owner decision on a new record kind and the design amendment | Planned |
| [E83-T02 · Long-term memory anchors](tickets/E83-T02-memory-anchors.md) | engineer | E83-T01, E59-T08's source rules | Planned |
| [E83-T03 · Identity restore and portability](tickets/E83-T03-identity-restore.md) | engineer | E83-T01, E53's sealed exchange | Planned |
| [E83-T99 · Finalise and hand off](tickets/E83-T99-finalise.md) | reviewer | E83-T01 to T03, E85-T01 to T04 | Planned |
