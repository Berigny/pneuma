# Epic 84 · Model abstraction and orchestration

Make inference a pluggable component: a registry of providers with their capabilities and costs, deterministic routing per task, session state rehydrated from the vault on every turn, and each output attributed to its model in the signed log.

The [provider registry](tickets/E84-T01-provider-registry.md) extends the spike's uniform provider interface. [Routing policies](tickets/E84-T02-routing-policies.md) are deterministic configuration checked by the rule engine, never a model's judgement about itself. [Rehydration and attribution](tickets/E84-T03-rehydration-attribution.md) remove the server's in-memory history and finish the model-attribution work started on 2026-12-30. The [review](tickets/E84-T99-finalise.md) checks Epic 85's scenarios across the registry.

[Background](findings/SYNTHESIS.md) · [Contract](epic-84.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-84-model-orchestration.spl)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E84-T01 · Provider registry with capabilities and costs](tickets/E84-T01-provider-registry.md) | engineer | None | Planned |
| [E84-T02 · Global inference preferences and task routing](tickets/E84-T02-routing-policies.md) | engineer | E84-T01 | Planned |
| [E84-T03 · Session rehydration and model attribution](tickets/E84-T03-rehydration-attribution.md) | engineer | E84-T01 and the E83-T01 signed identity handoff | In the spike |
| [E84-T04 · Pseudonymisation](tickets/E84-T04-pii-redaction.md) | engineer | None | See record |
| [E84-T05 · Leaderboards](tickets/E84-T05-leaderboard.md) | engineer | None | See record |
| [E84-T06 · Preference trial](tickets/E84-T06-preference-trial.md) | engineer | Synthetic fixtures only | See record |
| [E84-T07 · Independent live task evaluations](tickets/E84-T07-live-evaluations.md) | engineer | Local trial | See record |
| [E84-T08 · Private rebuild and provider continuity](tickets/E84-T08-provider-continuity.md) | engineer | Local trial | See record |
| [E84-T99 · Finalise and hand off](tickets/E84-T99-finalise.md) | reviewer | E84-T01 to T03, E85-T01 to T04 | Planned |

Use `identity-records-handoff-approved` only for a reviewed E83-T01 result. Record `routing-policy-approved` only after the owner specifies the per-task rules and permitted workers.

## Preference-led inference

The [owner direction](../../../docs/decisions.md#global-inference-preferences) defines T02's selection principles. An independent T06 trial can exercise them using synthetic credentials, catalogs and signed admissions. T02 activation still requires a verified registry and a deployment policy identifying allowed workers. T99 reviews both. No trial outcome creates an admission or spends money.

T07 evaluates individual tasks on admitted deployments. T08 tests private reconstruction and pre-dispatch switching. See the [host guide](../../../spikes/local-http-api/README.md#independent-evaluation-and-provider-availability). Both are opt-in trials. Independent task evidence cannot replace sponsor admission or a source grant.
