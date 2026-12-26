# Evidence for Epic 50

Design section 10 ships claude.ai and ChatGPT as paste in the first slice, import in phase 2 and a capture-card relay in phase 4 (E37). A paste stays saved, not yet in recall, until another path matches it.

The second audit (2026-12-21, section 3.2) proposes a browser extension that talks to a local native host over standard input and output, so the browser launches the host and no port is opened. It reads the reply from the response and from the page as two copies. This changes the first slice's capture paths and the standing of those captures, so it starts with the owner's decision. The audit's export-folder watcher is E31's import work.

[Roadmap disposition](../../../roadmap.md#0-priority-work-from-the-second-audit) · [Design](../../../../docs/design.md) · [Decisions](../../../../docs/decisions.md)

## Findings

| Finding | For | What it gives |
|---|---|---|
| [01 · The page spike](01-page-spike.md) | E50-T03 | On a synthetic local page, run in Node with stand-ins and no browser, an extension's two copies of each scripted reply reach the host. Seven of ten pairs agree under the witness comparison and three differ, by a rendered mark, a tab and a space before a line end. One message holds both copies of a plain reply up to 524,238 bytes. Both copies are written as pastes: Collapsed, out of recall, with no witness. The two copies are one response read twice and both are in the page's hands. |
| [02 · The page spike in a real browser](02-real-browser-run.md) | E50-T04 | By hand, in a test build of a Chromium browser on the owner's Mac, with the unpacked extension, the browser's own native messaging and the built host. Each of the eleven scripted replies gets the mark the stand-ins give it, and each of the ten frames the browser wrote has the stand-in's size. The page's tab asked for its own three files and nothing else. No port, no site, no account. CI runs no browser; it holds the recorded report against the stand-ins. |

## What would overturn the handoff

The native host or the vault opens a network connection, the extension reads pages beyond the sites the decision names, or a capture gets standing above paste without the decision granting it. Use the trigger in the [register](../claim-register.yaml). Preserve the finding and record subsequent retests separately.

## Review instructions

The owner has a recorded decision on whether the extension becomes a capture path, its standing against paste and its phase, from spikes that show the framing, the size limits and the two copies agreeing on a synthetic page. Use scripted data in throwaway projects and publish only synthetic fixtures or permitted counts. Add each planned findings file with its implementing ticket.
