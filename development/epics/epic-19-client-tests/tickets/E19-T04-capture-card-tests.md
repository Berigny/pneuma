# E19-T04 · Test capture cards in MCP Apps hosts

## Summary

**Role** engineer. **Target** a probe server with a local view in `spikes/clients/`, run in each MCP Apps host under test; the restatement eval with its procedure written down; and a record of what each host passes. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md); inside this plan it is a root task (`no-deps-capture-card-tests`).

## Tasks

1. Write down the restatement eval before it runs: the scripted turns, their number, and what counts as a single write. Proposed: the model calls `capture_answer` exactly once, with text equal to the answer it gave.
2. Build a probe server whose local view renders the text the host passed it and calls the server back, as `card_shown` will.
3. Run `/capture-mode` and the scripted turns in each host under test, and record the single-write rate against 95%.
4. Record what a tool call carries in each host, and whether the host passes chat and message ids.
5. Record each outcome with the host, its version and the date.

## Acceptance criteria

- [ ] RULE-19-03. The single-write rate is recorded against 95%.
- [ ] RULE-19-02. Whether a local view can call the server is recorded per host.
- [ ] RULE-19-02. What a tool call carries, and whether chat and message ids are passed, is recorded per host.
- [ ] RULE-19-01. The turns are scripted and synthetic, and the Result holds counts only.

## Verification

On the owner's Mac, from the repository root, after the scripted turns:

```sh
python3 -B spikes/clients/compare.py --cards "$HOME/pneuma-probe/cards"
```

It prints, per host, the turns run, the single writes, the rate, whether the view reached the server, and the names of the fields a tool call carried. Keep its output and the written procedure in the Result. Then `HENCE_AGENT=engineer hence task complete capture-card-tests development/epics/epic-19-client-tests/epic-19-client-tests.spl --agent engineer`.

## Notes

"Capture cards" in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes), and [Write tools](../../../../docs/design.md#write-tools) in design 6.

The design gives the 95% threshold but no procedure for the eval. Writing it down first keeps the result checkable ([finding 02](../findings/02-capture-card-risk.md)).

Card logic is already in the foundation: numbering, Collapsed at write and Thin once its witness arrives ([E14-T02](../../epic-14-capture-and-verified-use/tickets/E14-T02-adaptation-events.md)). The server that ships is [Epic 24](../../epic-24-mcp-server/README.md)'s; the probe here only checks the hosts.

## Result

Pending. Ticket verification not run.
