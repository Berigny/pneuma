# Epic 50 · Browser capture with no network

Find out whether a browser extension with a local native host can capture claude.ai and ChatGPT replies with no network, and with what standing, before any change to the first slice.

**Priority** From the [second audit's disposition](../../roadmap.md#0-priority-work-from-the-second-audit), planned 2026-12-21. Its decision tickets need the owner. A declined decision withdraws the tickets that wait on it, by its entry in `docs/decisions.md`.

**Entry** E50-T01 is the owner's decision to explore it and on what terms. E50-T02 and E50-T03 are synthetic spikes on a local test page. E50-T04, added on 2026-12-26 at the owner's request, keeps a by-hand run of that page in a test browser.

**Exit check** The owner has a recorded decision on whether the extension becomes a capture path, its standing against paste and its phase, from spikes that show the framing, the size limits and the two copies agreeing on a synthetic page.

**Handoff** Give E26 or E31 the spike results and the decision. E37's relay stays as planned unless the decision replaces it.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E50-T01 · Decide whether to explore a browser extension](tickets/E50-T01-extension-decision.md) | reviewer | none |
| [E50-T02 · Spike the native host's message framing](tickets/E50-T02-native-host-framing.md) | engineer | E50-T01 |
| [E50-T03 · Spike capture from a synthetic local chat page](tickets/E50-T03-extension-page-spike.md) | engineer | E50-T02 |
| [E50-T04 · Run the page spike in a real browser by hand](tickets/E50-T04-real-browser-run.md) | engineer | E50-T03 |
| [E50-T99 · Finalise and hand off](tickets/E50-T99-finalise.md) | reviewer | E50-T01, E50-T02, E50-T03, E50-T04 |

## Review

The native host or the vault opens a network connection, the extension reads pages beyond the sites the decision names, or a capture gets standing above paste without the decision granting it. If demonstrated, assert `extension-reaches-network`. Clear the finding only after a verified repair. Follow [initiation](../../INITIATION.md) for evidence and completion.

[Contract](epic-50.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-50-browser-capture.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
