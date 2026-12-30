# Epic 53 · Durability across years and devices

Explore an external timestamp for checkpoints and sync across devices without a hosted service, by the owner's decision, keeping the vault itself free of network code.

**Owner decision of 2026-12-30** ([decisions](../../../docs/decisions.md#model-agnostic-runtime)): no git forge holds canonical vault state. A signed mirror for backup, audit or exchange is optional and always subordinate to erasure; it is never the only copy. Sealed folder exchange stays the portability path.

**Priority** From the [second audit's disposition](../../roadmap.md#0-priority-work-from-the-second-audit), planned 2026-12-21. Its decision tickets need the owner. A declined decision withdraws the tickets that wait on it, by its entry in `docs/decisions.md`.

**Entry** E53-T01 is the owner's decision. Both spikes are synthetic and live outside the vault.

**Exit check** The owner has a recorded decision on timestamping and sync before accounts. The synthetic folder spike verifies exchanged records offline and shows what the receiving view can serve before and after a verified withdrawal or erasure.

**Handoff** Give E39 the timestamp spike and E38 the sync spike, with the decision on whether E38 still waits for E35.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E53-T01 · Decide which durability spikes to run](tickets/E53-T01-durability-decision.md) | reviewer | none |
| [E53-T02 · Spike an external timestamp for checkpoints](tickets/E53-T02-timestamp.md) | engineer | E53-T01 and a separately approved service (deferred) |
| [E53-T03 · Spike sync through a shared folder](tickets/E53-T03-folder-sync.md) | engineer | E53-T01 |
| [E53-T99 · Finalise and hand off](tickets/E53-T99-finalise.md) | reviewer | E53-T01, E53-T02, E53-T03 |

## Review

The timestamp service receives more than the checkpoint root, the folder exchange exceeds the scope recorded in E53-T01, the vault opens a connection, or the receiving vault serves an erased record after verifying its erasure. If demonstrated, assert `durability-spike-leaks`. Clear the finding only after a verified repair. Follow [initiation](../../INITIATION.md) for evidence and completion.

[Contract](epic-53.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-53-durable-across-years.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
