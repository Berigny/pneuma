# Epic 65 · Retrieval as evidence changes

Test the cost of maintaining indexes, neutral reconfirmation, safe answers after erasure and natural questions across domains.

**Entry** Four independent experiments follow [the review of Epic 64](../epic-64-checked-retrieval/findings/99-finalise.md). See the [scope decision](../../../docs/decisions.md#retrieval-as-evidence-changes).

**Exit check** Reproduce the comparisons with named tests and disclose losses. The performance targets are research questions. Missing a target is a result to report.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E65-T01 · Refresh lookup indexes as evidence changes](tickets/E65-T01-incremental.md) | engineer | None |
| [E65-T02 · Resolve naturally phrased questions across domains](tickets/E65-T02-natural.md) | engineer | None |
| [E65-T03 · Ask once for fresh support without disclosing the old value](tickets/E65-T03-reconfirm.md) | engineer | None |
| [E65-T04 · Keep erased corrections from restoring a stale current answer](tickets/E65-T04-continuity.md) | engineer | None |
| [E65-T99 · Review the evidence for continuous retrieval](tickets/E65-T99-finalise.md) | reviewer | E65-T01, E65-T02, E65-T03, E65-T04 |

## Review

[Findings and decision](findings/99-finalise.md) · [Contract](epic-65.contract.yaml) · [Claim register](claim-register.yaml) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
