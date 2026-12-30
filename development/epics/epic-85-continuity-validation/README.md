# Epic 85 · Identity-continuity validation

Measure whether the assistant stays itself: mid-session model swaps, context-window overflow, offline operation and device migration, with every loss and exclusion recorded rather than a persona claim taken on faith.

The [mid-session model-swap proof](tickets/E85-T01-model-swap-continuity.md) landed in the spike on 2026-12-30. [Overflow re-injection](tickets/E85-T02-overflow-reinjection.md), [offline degraded mode](tickets/E85-T03-offline-degraded.md) and [cross-device continuity](tickets/E85-T04-cross-device-continuity.md) complete the scenarios. The [review](tickets/E85-T99-finalise.md) feeds Epic 83, Epic 84 and Epic 29's acceptance.

[Background](findings/SYNTHESIS.md) · [Contract](epic-85.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-85-continuity-validation.spl)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E85-T01 · Mid-session model-swap continuity](tickets/E85-T01-model-swap-continuity.md) | engineer | None | In the spike |
| [E85-T02 · Context-overflow re-injection](tickets/E85-T02-overflow-reinjection.md) | engineer | E84-T03's rehydration | Planned |
| [E85-T03 · Offline recall and degraded mode](tickets/E85-T03-offline-degraded.md) | engineer | None | Planned |
| [E85-T04 · Cross-device identity continuity](tickets/E85-T04-cross-device-continuity.md) | engineer | E83-T01 and E83-T03 | Planned |
| [E85-T99 · Finalise and hand off](tickets/E85-T99-finalise.md) | reviewer | E85-T01 to T04 | Planned |

Record `rehydration-handoff-approved` from the E84-T03 result and `identity-restore-handoff-approved` from the E83-T03 restore and exchange result. Offline reading is independent of generation and the swap proof.
