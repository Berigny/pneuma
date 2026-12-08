# Epic 37 · Capture-card relay

**Status** Outline. Starts after acceptance of [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md). Scope to refine before starting.

Add a relay so capture cards work in claude.ai and ChatGPT. If the relay is hosted, accounts come with it. Scope to refine before starting.

**Exit check** Capture cards in claude.ai and ChatGPT reach the vault through the relay with their witness, and accounts arrive with it if it is hosted.

**Entry** Accept [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md), and assert `epic-29-handoff-accepted` in this plan. E37-T01 is the root task inside it. E37-T02 also waits for `relay-design-approved`. If the relay is hosted, a reviewer asserts that fact only after [E35-T99](../epic-35-accounts-release-one/tickets/E35-T99-finalise.md) is accepted too.

**Handoff** Provide the capture-card relay for claude.ai and ChatGPT, with relayed cards counted only once their witness arrives, the owner's hosting decision, and the ticket Results at the checked revision.

## Demo

Capture a card in a web chat and show it reach thin once its witness arrives.

1. In a scripted synthetic web chat with capture mode on, the model calls `capture_answer`, and the relay carries the call to the vault. The record is written collapsed.
2. The card renders the text it was passed and sends its hash through `card_shown`. The hash matches, and the record reaches thin.
3. A relayed card whose hash never arrives stays collapsed.
4. With the relay off, the app's no-network check passes.

## Reuse from earlier work

| Earlier work | What Epic 37 reuses |
|---|---|
| [E26-T03](../epic-26-capture-paths/tickets/E26-T03-desktop-capture-cards.md) | Capture cards in Desktop chat, with `capture_answer` and `card_shown`, which the relay carries to web chats. |
| [E19-T04](../epic-19-client-tests/tickets/E19-T04-capture-card-tests.md) | The capture-card tests in MCP Apps hosts, and whether hosts pass their own ids. |
| [E29-T03](../epic-29-first-slice-acceptance/tickets/E29-T03-app-no-network.md) | The app's no-network check, which must still pass while the relay is off. |
| [Epic 35](../epic-35-accounts-release-one/README.md) | The account service, which comes with the relay if it is hosted. |

## Planning artifacts

- [Contract](epic-37.contract.yaml)
- [Hence SPL plan](epic-37-capture-card-relay.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E37-T01 · Design the capture-card relay](tickets/E37-T01-relay-design.md) | engineer | [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md) | Outline |
| [E37-T02 · Build the capture-card relay](tickets/E37-T02-relay-build.md) | engineer | [E37-T01](tickets/E37-T01-relay-design.md) | Outline |
| [E37-T99 · Finalise and hand off](tickets/E37-T99-finalise.md) | reviewer | [E37-T02](tickets/E37-T02-relay-build.md) | Outline |
