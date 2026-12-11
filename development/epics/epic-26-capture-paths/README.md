# Epic 26 · Capture paths

**Status** Planned. Starts after acceptance of [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E19-T99](../epic-19-client-tests/tickets/E19-T99-finalise.md). Capture cards also wait for [E24-T99](../epic-24-mcp-server/tickets/E24-T99-finalise.md). Nothing has started.

Ship the capture paths whose phase 0 tests passed: the Claude Code plugin, Desktop sessions and Desktop chat capture cards, plus the paste box and hotkey.

**Exit check** Each capture path the client tests passed writes captures through the ingester, and pastes stay saved, not yet in recall, until another path matches them.

**Entry** Accept [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E19-T99](../epic-19-client-tests/tickets/E19-T99-finalise.md), and assert both handoffs in this plan. E26-T03 also needs [E24-T99](../epic-24-mcp-server/tickets/E24-T99-finalise.md), asserted as `epic-24-handoff-accepted`. E26-T01 to E26-T04 are root tasks inside it.

**Handoff** Provide each capture path the owner chose at E19-T05, writing through the ingester, or a Result that records it as not shipped with its test's evidence; the paste box and hotkey; and the ticket Results at the checked revision to Epic 29. Continue with [Epic 29](../epic-29-first-slice-acceptance/README.md) after review.

## Demo

Run a scripted Claude Code session: every turn lands in the signed log at its grade.

1. The plugin is installed in a throwaway project, with capture turned on for that project.
2. A scripted synthetic session runs, with a tool call, a rewind and an automated prompt.
3. Each turn is in the log at its grade, with the displayed text as its witness and the automated prompt under a non-person actor.
4. A paste of one reply from another chat shows as saved, not yet in recall, until another capture path matches it.

## Reuse from earlier work

| Earlier work | What Epic 26 reuses |
|---|---|
| [E19-T05](../epic-19-client-tests/tickets/E19-T05-capture-paths-record.md) | The paths the owner chose, with each test's outcome. |
| [E14-T01](../epic-14-capture-and-verified-use/tickets/E14-T01-turn-close.md) | Turn close, siblings, display copies and lateness. |
| [E14-T02](../epic-14-capture-and-verified-use/tickets/E14-T02-adaptation-events.md) | Automated prompts, pastes, and card numbering and states. |
| [E14-T03](../epic-14-capture-and-verified-use/tickets/E14-T03-taint-sources.md) | Taint sources from tool output, which per-client taint signals feed. |
| [E23-T01](../epic-23-app-and-ingester/tickets/E23-T01-app-binary.md) and [E23-T02](../epic-23-app-and-ingester/tickets/E23-T02-hook-spool.md) | The ingester and the hook spool. |
| [E24-T03](../epic-24-mcp-server/tickets/E24-T03-write-tools.md) | The capture-card tools in the server. |

## Planning artifacts

- [Contract](epic-26.contract.yaml)
- [Hence SPL plan](epic-26-capture-paths.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E26-T01 · Ship the Claude Code plugin](tickets/E26-T01-claude-code-plugin.md) | engineer | [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E19-T99](../epic-19-client-tests/tickets/E19-T99-finalise.md) | Planned |
| [E26-T02 · Capture Desktop sessions if their test passed](tickets/E26-T02-desktop-sessions.md) | engineer | [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E19-T99](../epic-19-client-tests/tickets/E19-T99-finalise.md) | Planned |
| [E26-T03 · Capture Desktop chat capture cards if their test passed](tickets/E26-T03-desktop-capture-cards.md) | engineer | [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md), [E19-T99](../epic-19-client-tests/tickets/E19-T99-finalise.md) and [E24-T99](../epic-24-mcp-server/tickets/E24-T99-finalise.md) | Planned |
| [E26-T04 · Add the paste box and hotkey](tickets/E26-T04-paste-and-hotkey.md) | engineer | [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E19-T99](../epic-19-client-tests/tickets/E19-T99-finalise.md) | Planned |
| [E26-T99 · Finalise and hand off](tickets/E26-T99-finalise.md) | reviewer | [E26-T01](tickets/E26-T01-claude-code-plugin.md), [E26-T02](tickets/E26-T02-desktop-sessions.md), [E26-T03](tickets/E26-T03-desktop-capture-cards.md) and [E26-T04](tickets/E26-T04-paste-and-hotkey.md) | Planned |

Handoffs are whole-epic. The four paths build side by side; capture cards also wait for Epic 24.
