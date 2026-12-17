# Epic 22 · Security and platform checks

**Status** In progress. It took the epic-18 handoff on 2026-12-16. [E22-T04](tickets/E22-T04-hostile-markdown.md) is done: hostile record text renders inert, checked in CI's `macos` job. [E22-T01](tickets/E22-T01-mcp-library-check.md) is done: rmcp 3.12.1 passes in every protocol revision it offers, checked in CI's `macos`, `msrv` and `deny` jobs. It took the epic-08 handoff on 2026-12-17. [E22-T03](tickets/E22-T03-keychain-restore.md) is done: restore from the keychain-held key alone after two erasures, and a show-once screen, checked in CI's `macos` job. For E22-T02 the owner chose a self-signed code-signing certificate made on the Mac (decisions, 2026-12-17); a checkpoint signed through a keychain-held key verifies, and `codesign` finds no identity in the certificate while it is untrusted, so signing with it waits on the owner's choice of how it is trusted. The owner chose to trust it once, by their own approval of the system's dialog (decisions, 2026-12-17): that run is built, as the keychain probe's ignored test `sign_once`, and waits on the owner, with the command in E22-T02's Result. [E22-T05](tickets/E22-T05-keychain-failed-run.md) makes E22-T03's throwaway-keychain test reach its failed run, which E22-T02's builder found it never did; it is a ticket of its own since E22-T03's record pins the test: done, closed on CI run 50043000947.

Run the security and platform checks foundation 8.1 leaves outside: the Rust MCP library and protocol revisions, signing, key restore with the keychain, and hostile markdown.

**Exit check** The MCP library, signing, keychain restore and hostile markdown checks each have a recorded result on the Mac.

**Entry** Accept [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and assert `epic-18-handoff-accepted` in this plan. E22-T03 also needs [E08-T99](../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md), asserted as `epic-08-handoff-accepted`. E22-T01 to E22-T04 are root tasks inside it, and E22-T05 needs E22-T03.

**Handoff** Provide a recorded result on the Mac for the MCP library and protocol probe, signing, keychain restore and hostile markdown, the probes in `spikes/`, the owner's choice of signing identity, and the ticket Results at the checked revision to Epics 24, 25 and 27. Continue with [Epic 24](../epic-24-mcp-server/README.md), [Epic 25](../epic-25-keys-and-signing/README.md) and [Epic 27](../epic-27-viewer/README.md) after review.

## Demo

Send a record with hostile markdown to the rendering prototype: no script runs and nothing loads.

1. A synthetic record holds a script tag, an inline event handler, a `javascript:` link, a remote image, a link to a remote page and raw HTML.
2. The rendering prototype shows it on the Mac with a network log running.
3. No script runs, and the log shows no request.
4. The MCP probe returns the 194-bit code of `spikes/vectors/round-trip.json` as a decimal string in each protocol revision it was run with.

## Reuse from earlier work

| Earlier work | What Epic 22 reuses |
|---|---|
| [The codes-and-walks spike](../../../docs/spikes/codes-and-walks.md) | The 194-bit code in `spikes/vectors/round-trip.json`, and the double it must never become. |
| [E08-T06](../epic-08-erasure-and-recovery/tickets/E08-T06-recovery-key.md) | `keys.recovery` and `restore` from the recovery secret alone, with question 7's default. |
| [E08-T01](../epic-08-erasure-and-recovery/tickets/E08-T01-key-file-rotation.md) and [E08-T02](../epic-08-erasure-and-recovery/tickets/E08-T02-erasure-steps.md) | Key-file rotation and erasure, which the restore test runs twice. |
| [E08-T04](../epic-08-erasure-and-recovery/tickets/E08-T04-checkpoint-and-export.md) | Checkpoints through the store's `Signer`, which the keychain signer probe signs. |

## Planning artifacts

- [Contract](epic-22.contract.yaml)
- [Hence SPL plan](epic-22-security-and-platform.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E22-T01 · Check the Rust MCP library and protocol revisions](tickets/E22-T01-mcp-library-check.md) | engineer | [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) | Done |
| [E22-T02 · Check signing on macOS](tickets/E22-T02-signing-check.md) | engineer | [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) | Planned |
| [E22-T03 · Test key restore with the keychain](tickets/E22-T03-keychain-restore.md) | engineer | [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and [E08-T99](../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md) | Done |
| [E22-T04 · Test hostile markdown rendering](tickets/E22-T04-hostile-markdown.md) | engineer | [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) | Done |
| [E22-T05 · Make the keychain probe's failed run hold its key](tickets/E22-T05-keychain-failed-run.md) | engineer | [E22-T03](tickets/E22-T03-keychain-restore.md) | Done |
| [E22-T99 · Finalise and hand off](tickets/E22-T99-finalise.md) | reviewer | [E22-T01](tickets/E22-T01-mcp-library-check.md), [E22-T02](tickets/E22-T02-signing-check.md), [E22-T03](tickets/E22-T03-keychain-restore.md), [E22-T04](tickets/E22-T04-hostile-markdown.md) and [E22-T05](tickets/E22-T05-keychain-failed-run.md) | Planned |

Handoffs are whole-epic. The four checks run side by side, and E22-T03 also waits for Epic 08. E22-T05, from a finding of E22-T02's, fixes a test of E22-T03's after it closed.
