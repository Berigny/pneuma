# Epic 31 · More clients and imports

**Status** Outline. Starts after acceptance of [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md). Scope to refine before starting.

Add Codex, Cursor and Gemini CLI capture, and claude.ai, ChatGPT and third-party audit-log imports. Scope to refine before starting.

**Exit check** Codex, Cursor and Gemini CLI capture, and claude.ai, ChatGPT and audit-log imports load, each with its own tests.

**Entry** Accept [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md), and assert `epic-29-handoff-accepted` in this plan. E31-T01 and E31-T02 are root tasks inside it and can run side by side.

**Handoff** Provide the Codex CLI, Cursor and Gemini CLI capture paths and the claude.ai, ChatGPT and audit-log imports, each with its own tests and synthetic fixtures, and the ticket Results at the checked revision.

## Demo

Import a synthetic export and match it to a captured reply.

1. A scripted synthetic Codex CLI session in a throwaway project delivers a turn through its hooks to the ingester, with its transcript as witness.
2. A synthetic claude.ai export is imported. Each record is labelled by source, and alternate versions become siblings.
3. A reply pasted earlier from the same synthetic chat matches the imported one, so the paste gains its witness. A second paste would not.

## Reuse from earlier work

| Earlier work | What Epic 31 reuses |
|---|---|
| [E26-T01](../epic-26-capture-paths/tickets/E26-T01-claude-code-plugin.md) | The Claude Code plugin, the pattern each new client's hooks follow. |
| [E26-T04](../epic-26-capture-paths/tickets/E26-T04-paste-and-hotkey.md) | The paste box and hotkey, whose pastes wait as saved, not yet in recall, until something matches them. |
| [E19-T01](../epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md) and [E19-T05](../epic-19-client-tests/tickets/E19-T05-capture-paths-record.md) | The client-test method on scripted synthetic chats, and the record of the capture paths the first slice ships. |
| [E14-T02](../epic-14-capture-and-verified-use/tickets/E14-T02-adaptation-events.md) and [E14-T03](../epic-14-capture-and-verified-use/tickets/E14-T03-taint-sources.md) | Adaptation events for pastes, and the taint sources each client adds its signals to. |
| [E23-T02](../epic-23-app-and-ingester/tickets/E23-T02-hook-spool.md) | The spool that keeps hook deliveries while the ingester is down. |

## Planning artifacts

- [Contract](epic-31.contract.yaml)
- [Hence SPL plan](epic-31-more-clients-and-imports.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E31-T01 · Add Codex, Cursor and Gemini CLI capture](tickets/E31-T01-more-client-hooks.md) | engineer | [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md) | Outline |
| [E31-T02 · Add claude.ai, ChatGPT and audit-log imports](tickets/E31-T02-imports.md) | engineer | [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md) | Outline |
| [E31-T99 · Finalise and hand off](tickets/E31-T99-finalise.md) | reviewer | [E31-T01](tickets/E31-T01-more-client-hooks.md) and [E31-T02](tickets/E31-T02-imports.md) | Outline |
