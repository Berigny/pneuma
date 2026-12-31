# Epic 88 · Canonical continuity packet (Phase B)

Prove model independence and automatic local/remote selection: a versioned canonical packet, deterministic adapter rendering, a complete worker registry with admission lifecycle, deterministic selection, and portable disclosure receipts.

The [canonical packet and adapter contract](tickets/E88-T01-canonical-packet.md) defines provider-neutral semantics. The [worker registry and admission lifecycle](tickets/E88-T02-worker-registry.md) completes capabilities, revisions, tariffs, evidence, expiry and revocation. [Selection and disclosure receipts](tickets/E88-T03-selection-receipts.md) binds grants and rechecks to dispatch. The [worker-independence gate](tickets/E88-T99-finalise.md) runs A → B → C with overflow, restart, correction, withdrawal and network loss.

[Background](findings/SYNTHESIS.md) · [Contract](epic-88.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-88-canonical-continuity-packet.spl)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E88-T01 · Canonical continuity packet and adapter rendering](tickets/E88-T01-canonical-packet.md) | engineer | E86-T02 and the Phase A exit handoff | Planned |
| [E88-T02 · Worker registry and admission lifecycle](tickets/E88-T02-worker-registry.md) | engineer | E88-T01 and E84-T01 | Planned |
| [E88-T03 · Selection policy and portable disclosure receipts](tickets/E88-T03-selection-receipts.md) | engineer | E88-T01, E88-T02 | Planned |
| [E88-T99 · Worker-independence exit gate](tickets/E88-T99-finalise.md) | reviewer | E88-T01 to T03 | Planned |

The [owner decisions](../../../docs/decisions.md#sovereign-continuity-and-release-decisions) allow synthetic preparation. Record a handoff only after reviewing the upstream evidence at its pinned revision. An implementation trial does not supply the handoff.
