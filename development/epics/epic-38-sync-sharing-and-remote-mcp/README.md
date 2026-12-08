# Epic 38 · Sync, sharing and remote MCP

**Status** Outline. Starts after acceptance of [E35-T99](../epic-35-accounts-release-one/tickets/E35-T99-finalise.md). Scope to refine before starting.

Sync a vault between machines with a stated merge rule for claims made offline, then sharing and remote MCP, the other hosted parts that bring sign-in. Scope to refine before starting.

**Exit check** Two machines sync a vault, claims made offline merge by the stated rule with no silent fork, and sharing and remote MCP meet the scope the owner records.

**Entry** Accept [E35-T99](../epic-35-accounts-release-one/tickets/E35-T99-finalise.md), and assert `epic-35-handoff-accepted` in this plan. E38-T01 and E38-T04 are root tasks inside it and can run side by side. E38-T02 and E38-T03 follow E38-T01 in order.

**Handoff** Provide sync between machines with the stated merge rule, sharing and remote MCP within the scope the owner records, and the ticket Results at the checked revision.

## Demo

Make conflicting place claims on two offline machines, sync, and show the merge rule's result.

1. Two machines hold one synthetic vault, linked to one test account.
2. Offline, the person places the same record at different categories on each machine.
3. After sync, both machines show the same place in force, and an event names the merge rule's set and why.

## Reuse from earlier work

| Earlier work | What Epic 38 reuses |
|---|---|
| [Epic 35](../epic-35-accounts-release-one/README.md) ([E35-T03](../epic-35-accounts-release-one/tickets/E35-T03-desktop-link-and-sessions.md)) | The account service and the desktop link, which sync, sharing and remote MCP all use. |
| [E05-T01](../epic-05-rule-sets/tickets/E05-T01-decide-reference-and-place-set.md) | The place set, whose outranking the merge rule must respect. |
| [E24-T01](../epic-24-mcp-server/tickets/E24-T01-mcp-crate-setup.md) | The local MCP server over stdio, which remote MCP extends. |
| [E16-T03](../epic-16-idle-pass-and-verifier/tickets/E16-T03-full-verifier.md) | The full verifier, which checks a synced log. |

## Planning artifacts

- [Contract](epic-38.contract.yaml)
- [Hence SPL plan](epic-38-sync-sharing-and-remote-mcp.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E38-T01 · State and test the merge rule](tickets/E38-T01-merge-rule.md) | engineer | [E35-T99](../epic-35-accounts-release-one/tickets/E35-T99-finalise.md) | Outline |
| [E38-T02 · Sync a vault between machines](tickets/E38-T02-sync-service.md) | engineer | [E38-T01](tickets/E38-T01-merge-rule.md) | Outline |
| [E38-T03 · Share records through the account service](tickets/E38-T03-sharing.md) | engineer | [E38-T02](tickets/E38-T02-sync-service.md) | Outline |
| [E38-T04 · Serve MCP to remote clients](tickets/E38-T04-remote-mcp.md) | engineer | [E35-T99](../epic-35-accounts-release-one/tickets/E35-T99-finalise.md) | Outline |
| [E38-T99 · Finalise and hand off](tickets/E38-T99-finalise.md) | reviewer | [E38-T03](tickets/E38-T03-sharing.md) and [E38-T04](tickets/E38-T04-remote-mcp.md) | Outline |
