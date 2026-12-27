# Epic 66 · Turn by turn chat

Measure verification reuse within each immutable chat read. Keep the chat UI, provider and vault separate.

**Entry** Use [the review of Epic 65](../epic-65-retrieval-continuity/findings/99-finalise.md). See the [scope decision](../../../docs/decisions.md#turn-by-turn-chat).

**Exit check** Reproduce the comparisons with named tests and disclose losses. Keep provider calls out of ordinary CI.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E66-T01 · Measure prior context in a scripted chat](tickets/E66-T01-chat.md) | engineer | None |
| [E66-T99 · Review the chat comparison](tickets/E66-T99-finalise.md) | reviewer | E66-T01 |

## Review

[Findings and decision](findings/99-finalise.md) · [Contract](epic-66.contract.yaml) · [Claim register](claim-register.yaml) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
