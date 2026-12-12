# E19-T01 · Test Claude Code hooks against Stop's message

## Summary

**Role** engineer. **Target** `spikes/clients/`, outside the workspace: a probe hook that writes each event's payload to a folder outside the repository, the scripted chats, and `compare.py`. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md); inside this plan it is a root task (`no-deps-claude-code-hooks`).

## Tasks

1. In a throwaway project, install a probe hook for each event the plugin will use: the prompt, the displayed text, tool use, Stop's message and the model.
2. Run scripted synthetic chats: plain turns, a tool call, a rewind, a repeated Stop and an automated prompt.
3. Compare the displayed text with Stop's message byte for byte, raw and after question 8's witness normalisation.
4. Measure each hook's latency, and record whether an automated prompt can be told from the person's.
5. Record each check as pass, fail or not run, with the client version, the macOS version and the date.
6. Run a scripted fork, a resume and a compaction, and record whether the hook input names the parent session for each, whether turn or prompt ids let a missed turn be seen, and where the model's name comes from.
7. Record each as given, not given or not run, with the field name and never a payload.

## Acceptance criteria

- [ ] RULE-19-01 and RULE-19-02. Every check recorded with the client version.
- [ ] RULE-19-02. Byte equality of displayed text and Stop's message is recorded per scripted turn, raw and after the witness normalisation.
- [ ] RULE-19-02. Hook latency, automated prompts, repeated Stops and rewinds each have pass, fail or not run.
- [ ] RULE-19-01. No real conversation is captured, and no payload is committed.
- [ ] RULE-19-02. For a fork, a resume and a compaction, whether the hook names a parent is recorded, with whether missed turns can be seen and where the model's name comes from.

## Verification

On the owner's Mac, from the repository root, after the scripted chats:

```sh
sw_vers -productVersion
claude --version
python3 -B spikes/clients/compare.py --runs "$HOME/pneuma-probe/claude-code"
```

`compare.py` prints, per scripted turn, whether the texts match raw and after the witness normalisation, and each hook's latency. It prints ids, byte counts and the first differing offset, never text. Keep its output in the Result. Then `HENCE_AGENT=engineer hence task complete claude-code-hooks development/epics/epic-19-client-tests/epic-19-client-tests.spl --agent engineer`.

## Notes

"Clients" in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes), and the Clients row of [foundation 8.1](../../../../docs/foundation.md#81-phase-0-items). [Copy per client](../../../../docs/design.md#copy-per-client) sets what the plugin delivers: the prompt, the displayed text as witness, tool use, Stop's message and the model.

[Shown](../../../../docs/design.md#shown): if the display hook's text differs from Stop's, both are written as siblings without the witness item. The foundation models this with synthetic events ([E14-T01](../../epic-14-capture-and-verified-use/tickets/E14-T01-turn-close.md)).

A difference beyond the witness normalisation goes to [E19-T05](E19-T05-capture-paths-record.md) as a question 8 decision ([finding 01](../findings/01-client-tests.md)).

Only scripted synthetic chats in throwaway projects ([AGENTS.md](../../../../AGENTS.md#data)). The probe writes outside the repository, and the Result holds counts and outcomes only.

Session parents, gap detection and the model's name feed [E14-T06](../../epic-14-capture-and-verified-use/tickets/E14-T06-session-lineage.md) and [E14-T07](../../epic-14-capture-and-verified-use/tickets/E14-T07-capture-gaps.md) ([decisions](../../../../docs/decisions.md), 2026-12-12). [E19-T02](E19-T02-desktop-sessions-and-files.md) records the same for Desktop sessions when it runs.

## Result

Pending. Ticket verification not run.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:claude-code-hooks"
context = "epic-19"
goal = "Each Claude Code hook check, and what the hooks report about sessions, is recorded with the client version."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-19-02"
says = "Byte equality, latency, automated prompts, repeated Stops and rewinds are recorded."
artifacts = [{ path = "development/epics/epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md", section = "Result" }]
checks = []
captured = []

[[claim]]
id = "rule-19-02-sessions"
says = "Whether hooks name a parent, show missed turns and give the model's name is recorded."
artifacts = [{ path = "development/epics/epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md", section = "Result" }]
checks = []
captured = []
```
