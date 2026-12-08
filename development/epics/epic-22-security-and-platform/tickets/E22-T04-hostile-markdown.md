# E22-T04 · Test hostile markdown rendering

## Summary

**Role** engineer. **Target** `spikes/render-probe/`: a rendering prototype for record text, and synthetic hostile records it must render inert. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md); inside this plan it is a root task (`no-deps-hostile-markdown`).

## Tasks

1. Write synthetic records with a script tag, inline event handlers, a `javascript:` link, remote images, a link to a remote page, an iframe and raw HTML.
2. Render each in the prototype, in the kind of web view the viewer will use, with remote loads blocked.
3. Check that no script runs, by a marker each script would set.
4. Check with a network log on the Mac that nothing remote loads.
5. Record each case's outcome with the web view and macOS versions.

## Acceptance criteria

- [ ] RULE-22-03. Every planted case renders inert.
- [ ] RULE-22-03. No case sets its marker, and the network log shows no request.

## Verification

On the owner's Mac, from the repository root:

```sh
sw_vers -productVersion
ls spikes/render-probe/cases
```

Open each case in the prototype with the network log running, as the prototype's README says, and record the outcomes. Then `HENCE_AGENT=engineer hence task complete hostile-markdown development/epics/epic-22-security-and-platform/epic-22-security-and-platform.spl --agent engineer`.

## Notes

Hostile markdown is a security check of [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes), and the last row of [foundation 8.1](../../../../docs/foundation.md#81-phase-0-items) leaves it outside.

The docs do not set how the viewer renders record text. The prototype records the choice it tests, and [E27-T01](../../epic-27-viewer/tickets/E27-T01-timeline-and-record-view.md) takes the settings that kept every case inert.

Records are synthetic, made for the test ([AGENTS.md](../../../../AGENTS.md#data)).

## Result

Pending. Ticket verification not run.
