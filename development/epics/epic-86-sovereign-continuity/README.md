# Epic 86 · Sovereign continuity (Phase A)

Close the baseline's P0 and critical P1 gaps: sealed identity and anchor payloads, an explicit identity state machine, the minimum recovery bundle, one checked rehydration path, and snapshot-plus-delta projections.

The [sealed-content custody ticket](tickets/E86-T01-sealed-payloads.md) is P0. The [identity and anchor state machine](tickets/E86-T02-identity-state-machine.md) defines valid transitions and golden vectors. The [recovery bundle](tickets/E86-T03-recovery-bundle.md) replaces "recovery key alone" acceptance. [Projection and rehydration](tickets/E86-T04-projection-rehydration.md) finishes one consistent snapshot with in-flight invalidation. The [review](tickets/E86-T99-finalise.md) runs the Phase A exit gate.

[Background](findings/SYNTHESIS.md) · [Roadmap and runtime review](findings/01-roadmap-review.md) · [Contract](epic-86.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-86-sovereign-continuity.spl)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E86-T01 · Sealed identity and anchor payloads](tickets/E86-T01-sealed-payloads.md) | engineer | E83-T01 | Planned |
| [E86-T02 · Identity and anchor state machine with golden vectors](tickets/E86-T02-identity-state-machine.md) | engineer | E86-T01 | Planned |
| [E86-T03 · Minimum recovery bundle](tickets/E86-T03-recovery-bundle.md) | engineer | E86-T02, E53's sealed exchange | Planned |
| [E86-T04 · One-position projection and rehydration](tickets/E86-T04-projection-rehydration.md) | engineer | E86-T03 and E84-T03 | Planned |
| [E86-T99 · Phase A exit gate](tickets/E86-T99-finalise.md) | reviewer | E86-T01 to T04 | Planned |

The [owner decisions](../../../docs/decisions.md#sovereign-continuity-and-release-decisions) allow synthetic preparation. Record a handoff only after reviewing the upstream evidence at its pinned revision. An implementation trial does not supply the handoff.
