# Epic 84 · Model abstraction and orchestration

Make inference a pluggable component: a registry of providers with their capabilities and costs, deterministic routing per task, session state rehydrated from the vault on every turn, and each output attributed to its model in the signed log.

The [provider registry](tickets/E84-T01-provider-registry.md) extends the spike's uniform provider interface. [Routing policies](tickets/E84-T02-routing-policies.md) are deterministic configuration checked by the rule engine, never a model's judgement about itself. [Rehydration and attribution](tickets/E84-T03-rehydration-attribution.md) remove the server's in-memory history and finish the model-attribution work started on 2026-12-30. The [review](tickets/E84-T99-finalise.md) checks Epic 85's scenarios across the registry.

[Background](findings/SYNTHESIS.md) · [Contract](epic-84.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-84-model-orchestration.spl)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E84-T01 · Provider registry with capabilities and costs](tickets/E84-T01-provider-registry.md) | engineer | None | Planned |
| [E84-T02 · Deterministic routing policies per task](tickets/E84-T02-routing-policies.md) | engineer | E84-T01 | Planned |
| [E84-T03 · Session rehydration and model attribution](tickets/E84-T03-rehydration-attribution.md) | engineer | E84-T01 and the E83-T01 signed identity handoff | In the spike |
| [E84-T99 · Finalise and hand off](tickets/E84-T99-finalise.md) | reviewer | E84-T01 to T03, E85-T01 to T04 | Planned |

Use `identity-records-handoff-approved` only for a reviewed E83-T01 result. Record `routing-policy-approved` only after the owner specifies the per-task rules and permitted workers.
