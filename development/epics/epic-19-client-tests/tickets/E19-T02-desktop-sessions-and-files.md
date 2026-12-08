# E19-T02 · Test Desktop sessions and attached files

## Summary

**Role** engineer. **Target** the probe and `compare.py` from [E19-T01](E19-T01-claude-code-hooks.md), run on Desktop sessions on the computer, and a table of which clients keep attached files, with their declared types. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md); inside this plan it is a root task (`no-deps-desktop-sessions-and-files`).

## Tasks

1. Run the probe hook through Desktop sessions on the computer, with the scripted chats of E19-T01.
2. Run the same checks: byte equality, hook latency, automated prompts, repeated Stops and rewinds.
3. Check whether a cloud-run chat reaches the hooks. Design 6 reports such chats as not captured.
4. Attach synthetic files of several declared types in each client under test, and record which clients keep them and with which declared types.
5. Record each outcome as pass, fail or not run, with the client version and date.

## Acceptance criteria

- [ ] RULE-19-02. Desktop results and attachment types recorded.
- [ ] RULE-19-02. Each check of E19-T01 has pass, fail or not run for Desktop sessions.
- [ ] RULE-19-01. Attached files are synthetic, and none is committed.

## Verification

On the owner's Mac, from the repository root, after the scripted chats:

```sh
sw_vers -productVersion
python3 -B spikes/clients/compare.py --runs "$HOME/pneuma-probe/desktop"
```

Record the Desktop version from its About window, and the attachment table, in the Result. Then `HENCE_AGENT=engineer hence task complete desktop-sessions-and-files development/epics/epic-19-client-tests/epic-19-client-tests.spl --agent engineer`.

## Notes

"Clients" in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes). [Copy per client](../../../../docs/design.md#copy-per-client): Desktop sessions on the computer use the same plugin, cloud-run chats are reported as not captured, and the path ships in the first slice if its test passes.

Which clients keep attached files, and their declared types, is a phase 0 item of design 10. Nothing in the foundation tests it ([finding 01](../findings/01-client-tests.md)).

Desktop sessions ship in [E26-T02](../../epic-26-capture-paths/tickets/E26-T02-desktop-sessions.md) only on a pass recorded here and chosen at [E19-T05](E19-T05-capture-paths-record.md).

## Result

Pending. Ticket verification not run.
