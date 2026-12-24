# Epic 24 · MCP server

**Status** Planned. Starts after acceptance of [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E22-T99](../epic-22-security-and-platform/tickets/E22-T99-finalise.md). [E24-T05](tickets/E24-T05-thin-mcp-spike.md), a thin MCP spike over today's vault that the owner asked for early, waited only for [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md), and is done. [E24-T06](tickets/E24-T06-code-tab-hooks.md), which the owner asked for next, adds Code tab hook capture to the spike, waited only for E24-T05, and is done.

The [desktop memory trial](tickets/E24-T07-desktop-memory.md) extends E24-T06 independently of the production handoff. The trial is optional. A reviewer records `stretch-desktop-memory-selected` for a trial run. Its evidence cannot qualify the production server. [Windows setup and exercise](../../../docs/spikes/mcp-thin.md#windows-desktop-trial) and [handoff for the next contributors](../../desktop-handoff.md).

Serve the foundation's read and write calls as MCP tools over stdio, with no login and no decision logic in the server.

**Exit check** The MCP server serves every read and write tool over stdio, with stdout for the protocol only, refusals as tool results and codes as strings in every protocol revision.

**Entry** Accept [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E22-T99](../epic-22-security-and-platform/tickets/E22-T99-finalise.md), and assert both handoffs in this plan. E24-T01 is the root task inside it.

**Handoff** Provide the MCP server crate over stdio with every read and write tool, the stdout canary, the refusal and protocol-revision tests in CI, and the ticket Results at the checked revision to Epics 26 and 29. Continue with [Epic 26](../epic-26-capture-paths/README.md) and [Epic 29](../epic-29-first-slice-acceptance/README.md) after review.

## Demo

Call recall over stdio from a client: codes arrive as strings and stdout holds only the protocol.

1. The app starts the server over stdio, with no login.
2. A client calls `recall` on a synthetic vault. Every code in the result is a decimal string.
3. A refused call comes back as a tool result with its `why_not` code.
4. At the most verbose log level, the canary finds nothing on stdout but protocol messages.

## Reuse from earlier work

| Earlier work | What Epic 24 reuses |
|---|---|
| [E22-T01](../epic-22-security-and-platform/tickets/E22-T01-mcp-library-check.md) | The library, its features and the probe's results in each protocol revision. |
| [E15-T01](../epic-15-recall-in-full/tickets/E15-T01-exact-half.md) to [E15-T04](../epic-15-recall-in-full/tickets/E15-T04-views.md) | `recall`, `get`, the brief, `why`, and the `lineage`, `history`, `places` and `session` views as library calls. |
| [E16-T03](../epic-16-idle-pass-and-verifier/tickets/E16-T03-full-verifier.md) | `verify` in full. |
| [E14-T02](../epic-14-capture-and-verified-use/tickets/E14-T02-adaptation-events.md) and [E14-T05](../epic-14-capture-and-verified-use/tickets/E14-T05-model-written-records.md) | Card numbering and states, and model-written notes, decisions and supersessions, written no higher than thin. |
| [E23-T01](../epic-23-app-and-ingester/tickets/E23-T01-app-binary.md) | The app binary and its ingester, the vault's only writer. |

## Planning artifacts

- [Contract](epic-24.contract.yaml)
- [Hence SPL plan](epic-24-mcp-server.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E24-T01 · Add the MCP server crate](tickets/E24-T01-mcp-crate-setup.md) | engineer | [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E22-T99](../epic-22-security-and-platform/tickets/E22-T99-finalise.md) | Planned |
| [E24-T02 · Serve the read tools](tickets/E24-T02-read-tools.md) | engineer | [E24-T01](tickets/E24-T01-mcp-crate-setup.md) | Planned |
| [E24-T03 · Serve the write tools](tickets/E24-T03-write-tools.md) | engineer | [E24-T01](tickets/E24-T01-mcp-crate-setup.md) | Planned |
| [E24-T04 · Check stdout, refusals and protocol revisions](tickets/E24-T04-stdout-and-protocol-checks.md) | engineer | [E24-T02](tickets/E24-T02-read-tools.md) and [E24-T03](tickets/E24-T03-write-tools.md) | Planned |
| [E24-T05 · Thin MCP spike over today's vault](tickets/E24-T05-thin-mcp-spike.md) | engineer | [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) only | Done |
| [E24-T06 · Code tab hook capture in the thin MCP spike](tickets/E24-T06-code-tab-hooks.md) | engineer | [E24-T05](tickets/E24-T05-thin-mcp-spike.md) | Done |
| [E24-T07 Local desktop memory trial](tickets/E24-T07-desktop-memory.md) | engineer | [E24-T06](tickets/E24-T06-code-tab-hooks.md) and selection of the trial | [record](tickets/E24-T07-desktop-memory.md) |
| [E24-T08 · One command to set up the trial](tickets/E24-T08-trial-setup.md) | engineer | [E24-T06](tickets/E24-T06-code-tab-hooks.md) | [record](tickets/E24-T08-trial-setup.md) |
| [E24-T09 · One trial memory for open chats and devices](tickets/E24-T09-shared-memory.md) | engineer | [E24-T08](tickets/E24-T08-trial-setup.md) | [record](tickets/E24-T09-shared-memory.md) |
| [E24-T10 · Set a second, different prompt in one turn aside and name it](tickets/E24-T10-second-prompt.md) | engineer | [E24-T06](tickets/E24-T06-code-tab-hooks.md) | [record](tickets/E24-T10-second-prompt.md) |
| [E24-T99 · Finalise and hand off](tickets/E24-T99-finalise.md) | reviewer | [E24-T04](tickets/E24-T04-stdout-and-protocol-checks.md) | Planned |

Handoffs are whole-epic. The crate comes first; the read and write tools build on it side by side, and the checks need both.
