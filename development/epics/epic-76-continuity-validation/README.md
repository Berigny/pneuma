# Epic 76 · Identity-continuity validation

Measure whether the assistant stays itself: mid-session model swaps, context-window overflow, offline operation and device migration, with every loss and exclusion recorded rather than a persona claim taken on faith.

The [mid-session model-swap proof](tickets/E76-T01-model-swap-continuity.md) landed in the spike on 2026-12-30. [Overflow re-injection](tickets/E76-T02-overflow-reinjection.md), [offline degraded mode](tickets/E76-T03-offline-degraded.md) and [cross-device continuity](tickets/E76-T04-cross-device-continuity.md) complete the scenarios. The [review](tickets/E76-T99-finalise.md) feeds Epic 74, Epic 75 and Epic 29's acceptance.

[Background](findings/SYNTHESIS.md) · [Contract](epic-76.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-76-continuity-validation.spl)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E76-T01 · Mid-session model-swap continuity](tickets/E76-T01-model-swap-continuity.md) | engineer | None | In the spike |
| [E76-T02 · Context-overflow re-injection](tickets/E76-T02-overflow-reinjection.md) | engineer | E75-T03's rehydration | Planned |
| [E76-T03 · Offline recall and degraded mode](tickets/E76-T03-offline-degraded.md) | engineer | None | Planned |
| [E76-T04 · Cross-device identity continuity](tickets/E76-T04-cross-device-continuity.md) | engineer | E74-T01 and E74-T03 | Planned |
| [E76-T99 · Finalise and hand off](tickets/E76-T99-finalise.md) | reviewer | E76-T01 to T04 | Planned |
