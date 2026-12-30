# Epic 62 · Online inference chat bridge with ledger capture

**Status** Planned. Independent of the foundation; writes to a local throwaway vault only, never to a committed store.

**Scope** Build a standalone local chat application in `spikes/chat-bridge/` with a custom chat UI and a model switcher. Prompts are sent to online inference providers through Playwright in the background; replies return to the UI and both prompt and reply are written to a Pneuma vault through `pneuma-capture`. Initial online providers are Duck.ai and Google Search AI; a `MockProvider` drives tests.

**Scope amendment, owner direction of 2026-12-30.** The throwaway-vault scope is retired. The bridge becomes the seed of the model-agnostic assistant runtime: a persistent vault, session state rehydrated from the log rather than a server's memory, and identity from signed records instead of the sidecar `identity.json`. That work is planned in [Epic 74](../epic-74-identity-core/README.md), [Epic 75](../epic-75-model-orchestration/README.md) and [Epic 76](../epic-76-continuity-validation/README.md); the mid-session model-swap proof of 2026-12-30 is E76-T01.

**Exit check** A user can open the chat UI, choose a provider, send a prompt, receive a reply, and verify in a throwaway vault that both prompt and reply were captured as linked turn records.

**Entry** Owner agreement to the scope above. Does not depend on Epic 61's isolated spike.

**Handoff** If the pattern works, the capture bridge and provider trait can inform the app's later capture paths (Epic 26) and client integrations.

## Planning artifacts

- [Contract](epic-62.contract.yaml)
- [Hence SPL plan](epic-62-chat-bridge.spl)
- [Claim register](claim-register.yaml)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E62-T01 · Rust capture bridge](tickets/E62-T01-capture-bridge.md) | engineer | none | Planned |
| [E62-T02 · Playwright provider abstraction](tickets/E62-T02-playwright-providers.md) | engineer | E62-T01 | Planned |
| [E62-T03 · Chat server and model switcher API](tickets/E62-T03-chat-server.md) | engineer | E62-T02 | Planned |
| [E62-T04 · Custom chat UI](tickets/E62-T04-chat-ui.md) | engineer | E62-T03 | Planned |
| [E62-T99 · Finalise and hand off](tickets/E62-T99-finalise.md) | reviewer | E62-T01, E62-T02, E62-T03, E62-T04 | Planned |
