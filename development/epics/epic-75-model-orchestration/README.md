# Epic 75 · Model abstraction and orchestration

Make inference a pluggable component: a registry of providers with their capabilities and costs, deterministic routing per task, session state rehydrated from the vault on every turn, and each output attributed to its model in the signed log.

The [provider registry](tickets/E75-T01-provider-registry.md) extends the spike's uniform provider interface. [Routing policies](tickets/E75-T02-routing-policies.md) are deterministic configuration checked by the rule engine, never a model's judgement about itself. [Rehydration and attribution](tickets/E75-T03-rehydration-attribution.md) remove the server's in-memory history and finish the model-attribution work started on 2026-12-30. The [review](tickets/E75-T99-finalise.md) checks Epic 76's scenarios across the registry.

[Background](findings/SYNTHESIS.md) · [Contract](epic-75.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-75-model-orchestration.spl)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E75-T01 · Provider registry with capabilities and costs](tickets/E75-T01-provider-registry.md) | engineer | None | Planned |
| [E75-T02 · Deterministic routing policies per task](tickets/E75-T02-routing-policies.md) | engineer | E75-T01 | Planned |
| [E75-T03 · Session rehydration and model attribution](tickets/E75-T03-rehydration-attribution.md) | engineer | E74-T01 for the signed identity core | In the spike |
| [E75-T99 · Finalise and hand off](tickets/E75-T99-finalise.md) | reviewer | E75-T01 to T03, E76-T01 to T04 | Planned |
