# Epic 19 · Client and capture-card tests

**Status** In progress. [E19-T01](tickets/E19-T01-claude-code-hooks.md) is done: the hooks' display text matched Stop's message in every scripted turn, closed on CI run 50218555526. E19-T04's headless run is recorded and below its target; E19-T02 and E19-T03 need the owner at the Mac.

Run design 10's client and capture-card tests against real clients on scripted synthetic chats. Their results decide which capture paths the first slice ships.

**Exit check** Each phase 0 client and capture-card test has a recorded result, and the first slice's capture paths are the owner's recorded decision.

**Entry** Accept [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and assert `epic-18-handoff-accepted` in this plan. E19-T01 to E19-T04 are root tasks inside it.

**Handoff** Provide a recorded pass, fail or not run for each phase 0 client and capture-card test, with its client version and date, the probe and compare scripts in `spikes/clients/`, the owner's choice of first-slice capture paths and any normalisation change in `docs/decisions.md`, and the ticket Results at the checked revision to Epic 26. Continue with [Epic 26](../epic-26-capture-paths/README.md) after review.

## Demo

Replay a scripted Claude Code session and compare the displayed text with Stop's message byte for byte.

1. In a throwaway project, a probe hook writes each hook event's payload to a folder outside the repository.
2. A scripted synthetic chat runs, with a tool call, a rewind and a repeated Stop.
3. `compare.py` compares the displayed text with Stop's message byte for byte, raw and after question 8's witness normalisation. It prints ids, byte counts and the first differing offset, never text.
4. The Result records pass, fail or not run for each check, with the client version and date.

## Reuse from earlier work

| Earlier work | What Epic 19 reuses |
|---|---|
| [E14-T01](../epic-14-capture-and-verified-use/tickets/E14-T01-turn-close.md) | The hook-event model: turn close, siblings from repeated stops and rewinds, display copies and lateness, which these tests check against real clients. |
| [E14-T02](../epic-14-capture-and-verified-use/tickets/E14-T02-adaptation-events.md) | Automated prompts as a non-person actor, pastes, and card logic: numbering, Collapsed at write and Thin once the witness arrives. |
| [E05-T02](../epic-05-rule-sets/tickets/E05-T02-evidence-set.md) | The evidence set's compare and witness normalisations as parameters, so a change is a new version of the set (question 8). |
| [E18-T01](../epic-18-mac-workspace/tickets/E18-T01-mac-checkout.md) | The Mac, its versions and its local checks. |

## Planning artifacts

- [Contract](epic-19.contract.yaml)
- [Hence SPL plan](epic-19-client-tests.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E19-T01 · Test Claude Code hooks against Stop's message](tickets/E19-T01-claude-code-hooks.md) | engineer | [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) | Done |
| [E19-T02 · Test Desktop sessions and attached files](tickets/E19-T02-desktop-sessions-and-files.md) | engineer | [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) | Planned |
| [E19-T03 · Test copy buttons against exports and the hotkey](tickets/E19-T03-copy-and-export-match.md) | engineer | [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) | Planned |
| [E19-T04 · Test capture cards in MCP Apps hosts](tickets/E19-T04-capture-card-tests.md) | engineer | [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) | Planned |
| [E19-T05 · Record the capture paths the first slice ships](tickets/E19-T05-capture-paths-record.md) | reviewer | [E19-T01](tickets/E19-T01-claude-code-hooks.md), [E19-T02](tickets/E19-T02-desktop-sessions-and-files.md), [E19-T03](tickets/E19-T03-copy-and-export-match.md) and [E19-T04](tickets/E19-T04-capture-card-tests.md) | Planned |
| [E19-T99 · Finalise and hand off](tickets/E19-T99-finalise.md) | reviewer | [E19-T05](tickets/E19-T05-capture-paths-record.md) | Planned |

Handoffs are whole-epic. E19-T01 to E19-T04 run side by side, and E19-T05 needs all four.
