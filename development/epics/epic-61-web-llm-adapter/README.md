# Epic 61 · Web-inference adapter (isolated spike)

**Status** Planned. Independent of the foundation; does not block or replace any first-slice work.

**Scope** Build an isolated, modular spike in `spikes/web-inference-adapter/` that exposes a local `/v1/chat/completions` endpoint. The spike abstracts inference backends behind a `Provider` trait, runs deterministic hygiene checks, and retries on failure. It returns text and provenance metadata only; it never writes to the Pneuma ledger.

**Exit check** The spike builds in its own workspace, its mock-backed tests pass, and its protocol response shape and metadata are documented.

**Entry** None. This epic is an independent experiment.

**Handoff** If the owner decides to pursue a web-inference backend, the spike's trait and metadata schema move into Epic 28 or a later app epic. No handoff is required for closure.

## Planning artifacts

- [Contract](epic-61.contract.yaml)
- [Hence SPL plan](epic-61-web-llm-adapter.spl)
- [Claim register](claim-register.yaml)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E61-T01 · Scaffold the isolated adapter](tickets/E61-T01-adapter-spike.md) | engineer | none | Planned |
| [E61-T02 · Browser-automation provider](tickets/E61-T02-browser-provider.md) | engineer | E61-T01 | Planned |
| [E61-T99 · Finalise and hand off](tickets/E61-T99-finalise.md) | reviewer | E61-T01, E61-T02 | Planned |
