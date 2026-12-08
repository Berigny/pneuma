# E19-T03 · Test copy buttons against exports and the hotkey

## Summary

**Role** engineer. **Target** a comparison of the copy button with the export for claude.ai and ChatGPT, and a record of what the hotkey reads. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md); inside this plan it is a root task (`no-deps-copy-and-export-match`).

## Tasks

1. In claude.ai and ChatGPT, run a scripted synthetic chat made for the test.
2. Copy a reply with the client's copy button, then export the chat with the client's own export.
3. Compare the copied text with the same reply in the export, byte for byte and after the quote normalisation.
4. Record what a global hotkey on the Mac reads from each client: the clipboard, the current selection, or neither.
5. Record the client, the date and each outcome. Delete the test chats afterwards.

## Acceptance criteria

- [ ] RULE-19-02. Copy-button and export comparison recorded per client.
- [ ] RULE-19-02. What the hotkey reads is recorded per client.
- [ ] RULE-19-01. The chats are scripted and synthetic, and no export is committed.

## Verification

On the owner's Mac, from the repository root, after the copies and exports:

```sh
python3 -B spikes/clients/compare.py --copy-vs-export "$HOME/pneuma-probe/web"
```

It prints, per client and reply, whether the copy matches the export raw and after the quote normalisation, with byte counts only. Keep its output in the Result. Then `HENCE_AGENT=engineer hence task complete copy-and-export-match development/epics/epic-19-client-tests/epic-19-client-tests.spl --agent engineer`.

## Notes

"Clients" in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes). [Copy per client](../../../../docs/design.md#copy-per-client): claude.ai and ChatGPT get the paste box and hotkey in the first slice, and import in phase 2.

[Pastes are kept](../../../../docs/design.md#copy-per-client): a paste is written as "saved, not yet in recall" until another capture path matches it ([decisions.md, 2026-12-05](../../../../docs/decisions.md#2026-12-05), D4). For these clients that path is a later import, so the copy and the export must agree byte for byte after normalisation.

What the hotkey reads sets what [E26-T04](../../epic-26-capture-paths/tickets/E26-T04-paste-and-hotkey.md) builds.

## Result

Pending. Ticket verification not run.
