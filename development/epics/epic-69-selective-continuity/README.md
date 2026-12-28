# Epic 69 · Selective continuity

Test whether independent read boundaries and explicit live corrections can reduce unnecessary loss while keeping stale material out of context.

**Entry** The [owner decision](../../../docs/decisions.md#subject-interpretation-and-selective-continuity) covers synthetic tests only. Initial engineering tickets can start independently against the [published interfaces](../../../spikes/blind-recall/subject-trials.md). Compare integrated results only once the participating implementations are present.

**Exit** Independent review of the pinned cases and measured losses. Leave adoption and release to their own decisions.

| Ticket | Role | Depends on |
|---|---|---|
| [E69-T01 · Rebuild current authority after a loss](tickets/E69-T01-boundaries.md) | engineer | None |
| [E69-T02 · Check explicit corrections before release](tickets/E69-T02-changes.md) | engineer | None |
| [E69-T03 · Exercise handoff and replay jointly](tickets/E69-T03-probe.md) | engineer | None |
| [E69-T04 · Select an eligible citation for the settled value](tickets/E69-T04-citations.md) | engineer | E69-T03 |
| [E69-T99 · Review the loss and disclosure comparison](tickets/E69-T99-finalise.md) | reviewer | E69-T01, E69-T02, E69-T03, E69-T04 |

[Contract](epic-69.contract.yaml) · [Claim register](claim-register.yaml) · [Findings](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)

## Local controls

[01 boundaries](findings/01-boundaries.md) · [02 changes](findings/02-changes.md) · [03 probe](findings/03-probe.md) · [04 citations](findings/04-citations.md)
