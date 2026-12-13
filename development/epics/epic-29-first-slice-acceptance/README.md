# Epic 29 · First-slice acceptance

**Status** Planned. Starts after acceptance of [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md), [E24-T99](../epic-24-mcp-server/tickets/E24-T99-finalise.md), [E25-T99](../epic-25-keys-and-signing/tickets/E25-T99-finalise.md), [E26-T99](../epic-26-capture-paths/tickets/E26-T99-finalise.md), [E27-T99](../epic-27-viewer/tickets/E27-T99-finalise.md) and [E28-T99](../epic-28-similarity-runtime/tickets/E28-T99-finalise.md). The first slice has not started.

Run MVP checks (a) to (y) on the real app, including the parts the foundation could not run: real clients, the app's network half and the real model.

**Exit check** Every MVP check (a) to (y) passes on the real app, or the owner has recorded why one does not.

**Entry** Accept [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md), [E24-T99](../epic-24-mcp-server/tickets/E24-T99-finalise.md), [E25-T99](../epic-25-keys-and-signing/tickets/E25-T99-finalise.md), [E26-T99](../epic-26-capture-paths/tickets/E26-T99-finalise.md), [E27-T99](../epic-27-viewer/tickets/E27-T99-finalise.md) and [E28-T99](../epic-28-similarity-runtime/tickets/E28-T99-finalise.md), and assert each handoff in this plan. E29-T01 to E29-T04 are root tasks inside it and can run side by side. E29-T05 gathers their results.

**Handoff** Provide the results of MVP checks (a) to (y) on the real app, with each check's evidence, the owner's recorded reason for any check that does not pass, and the ticket Results at the checked revision to Epics 30, 31, 32, 33, 35, 37 and 39. Continue with [Epic 30](../epic-30-categories/README.md), [Epic 31](../epic-31-more-clients-and-imports/README.md), [Epic 32](../epic-32-windows-linux-and-mirror/README.md), [Epic 33](../epic-33-links-hints-and-recalibration/README.md), [Epic 35](../epic-35-accounts-release-one/README.md), [Epic 37](../epic-37-capture-card-relay/README.md) and [Epic 39](../epic-39-checkpoint-signing-and-key-rotation/README.md) after review.

## Demo

Walk the MVP table (a) to (y) on the app with each check's evidence.

1. Run the MVP matrix suite of [E17-T04](../epic-17-freeze-and-hardening/tickets/E17-T04-mvp-suite.md) on the app's build, on MemLog and SqliteLog.
2. In a throwaway project, a scripted Claude Code session records a decision, and Claude Desktop recalls it through the MCP server as a verified hit. No hook adds model output.
3. While the app, its ingester and the MCP server run a scripted session, no process holds a network socket.
4. The same recall, run twice on one Mac with the chosen similarity model, gives identical inferred lists.
5. The table gives each check pass, fail or not run, with its evidence, and the owner's reason beside any check that does not pass.

## Reuse from earlier work

| Earlier work | What Epic 29 reuses |
|---|---|
| [E17-T04](../epic-17-freeze-and-hardening/tickets/E17-T04-mvp-suite.md) | The MVP matrix suite, which runs every CI-runnable check on both log kinds. |
| [E15-T03](../epic-15-recall-in-full/tickets/E15-T03-get-brief-and-two-clients.md) | The `two-clients` scenario with synthetic clients, which MVP (a) repeats with real ones. |
| [E19-T01](../epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md) | The scripted synthetic chats and throwaway projects of the client tests. |
| [E23-T01](../epic-23-app-and-ingester/tickets/E23-T01-app-binary.md) and [E24-T04](../epic-24-mcp-server/tickets/E24-T04-stdout-and-protocol-checks.md) | The app binary with its ingester, and the MCP server's stdout and protocol checks. |
| [E26-T01](../epic-26-capture-paths/tickets/E26-T01-claude-code-plugin.md) | The Claude Code plugin whose hooks MVP (h) checks. |
| [E28-T03](../epic-28-similarity-runtime/tickets/E28-T03-inferred-list-check.md) | The inferred-list check with the real model, which MVP (r) repeats on the app. |

## Planning artifacts

- [Contract](epic-29.contract.yaml)
- [Hence SPL plan](epic-29-first-slice-acceptance.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E29-T01 · Run the MVP suite on the app's build](tickets/E29-T01-mvp-suite-on-app.md) | engineer | [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md), [E24-T99](../epic-24-mcp-server/tickets/E24-T99-finalise.md), [E25-T99](../epic-25-keys-and-signing/tickets/E25-T99-finalise.md), [E26-T99](../epic-26-capture-paths/tickets/E26-T99-finalise.md), [E27-T99](../epic-27-viewer/tickets/E27-T99-finalise.md) and [E28-T99](../epic-28-similarity-runtime/tickets/E28-T99-finalise.md) | Planned |
| [E29-T02 · Check recall across real clients and hook output](tickets/E29-T02-cross-client-checks.md) | engineer | [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md), [E24-T99](../epic-24-mcp-server/tickets/E24-T99-finalise.md), [E25-T99](../epic-25-keys-and-signing/tickets/E25-T99-finalise.md), [E26-T99](../epic-26-capture-paths/tickets/E26-T99-finalise.md), [E27-T99](../epic-27-viewer/tickets/E27-T99-finalise.md) and [E28-T99](../epic-28-similarity-runtime/tickets/E28-T99-finalise.md) | Planned |
| [E29-T03 · Check the app makes no network connection](tickets/E29-T03-app-no-network.md) | engineer | [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md), [E24-T99](../epic-24-mcp-server/tickets/E24-T99-finalise.md), [E25-T99](../epic-25-keys-and-signing/tickets/E25-T99-finalise.md), [E26-T99](../epic-26-capture-paths/tickets/E26-T99-finalise.md), [E27-T99](../epic-27-viewer/tickets/E27-T99-finalise.md) and [E28-T99](../epic-28-similarity-runtime/tickets/E28-T99-finalise.md) | Planned |
| [E29-T04 · Check inferred lists on the app with the real model](tickets/E29-T04-real-model-check.md) | engineer | [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md), [E24-T99](../epic-24-mcp-server/tickets/E24-T99-finalise.md), [E25-T99](../epic-25-keys-and-signing/tickets/E25-T99-finalise.md), [E26-T99](../epic-26-capture-paths/tickets/E26-T99-finalise.md), [E27-T99](../epic-27-viewer/tickets/E27-T99-finalise.md) and [E28-T99](../epic-28-similarity-runtime/tickets/E28-T99-finalise.md) | Planned |
| [E29-T06 · Compare with built-in memory on scripted tasks](tickets/E29-T06-memory-comparison.md) | engineer | The handoffs of Epics 23 to 28 | Planned |
| [E29-T05 · Record every MVP check](tickets/E29-T05-mvp-record.md) | reviewer | [E29-T01](tickets/E29-T01-mvp-suite-on-app.md) to [E29-T04](tickets/E29-T04-real-model-check.md) and [E29-T06](tickets/E29-T06-memory-comparison.md) | Planned |
| [E29-T99 · Finalise and hand off](tickets/E29-T99-finalise.md) | reviewer | [E29-T05](tickets/E29-T05-mvp-record.md) | Planned |

E29-T01 to E29-T04 each carry the six first-slice handoffs, so none starts before Epics 23 to 28 are accepted. E29-T05 needs only their results inside this plan.
