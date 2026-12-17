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

Built on the owner's Mac on 2026-12-17. The scripted chats did not run: the client refused every headless turn for want of a login. No CI run has passed yet.

**Versions.** Claude Code 2.1.314 (`claude --version`), macOS 26.5.2 (25F84) on an Intel Mac (x86_64). Checked on 2026-12-17.

**What was built.** In [`spikes/clients/`](../../../../spikes/clients/README.md), outside the workspace: `probe_hook.py`, a command hook that writes each hook input with its arrival time to a folder outside the repository, can block a turn's first Stop (the repeated Stop) and can write nothing (a lost hook); `chats.py`, seven scripted synthetic chats in 16 headless invocations, each in its own throwaway project with the probe in that project's `.claude/settings.json`, covering plain turns, a tool call, a repeated Stop, an automated follow-up, a rewind, a resume, a fork, a continue, a compaction and a missed turn; and `compare.py`, which reports per Stop the displayed text (the MessageDisplay hook's deltas) against Stop's `last_assistant_message`, raw and after the witness normalisation, with timings, field names and transcript counts, and writes no chat text. Its normalisation is checked against `spikes/vectors/match/normalise.json`. The tests (`test_compare.py`, 23) passed on this Mac, and CI's `vectors` job runs them ([CI contract](../../../../docs/contracts/ci.md), reading 57).

**Why the chats did not run.** Started outside the desktop host, with a clean environment, the client's stored login key is refused: every turn ended in StopFailure with `error` = `authentication_failed`, the API answering 401. `claude auth status` reports a login, so it is the key, not its absence. Started with the host session's environment instead, the client also reports no login, and borrowing that session's access would not be the owner's own client. Three headless invocations were made, all refused before any model answered. To run: log in to Claude Code in a terminal (`claude auth login`), check that one headless call answers, then run the commands in Verification.

**Checks.** "Not run" means the client never reached a model, so the check has no outcome. What the refused runs showed is given where it bears on the check, as field names only.

| Check | Outcome | What is known |
|---|---|---|
| Displayed text against Stop's message, byte for byte, per scripted turn, raw | not run | MessageDisplay fires in print mode (`-p`). On the refused turn the displayed line, StopFailure's `last_assistant_message` and the client's answer were the same 34 bytes; that is the client's own error line, not a reply, so it decides nothing. |
| The same after the witness normalisation | not run | As above. |
| Hook latency | not run | `compare.py` checks each Stop against the displayed text's last flush (bound 2,000 ms) and the client's exit. On the refused turn StopFailure came 46 ms after the display's last flush and 1,205 ms before the client exited. |
| An automated prompt told from the person's | not run | UserPromptSubmit's `source` field was not given in print mode, on both refused runs. The transcript's prompt entries carry `promptSource` and `turnOrigin` (both `sdk` for a `-p` prompt). |
| Repeated Stop | not run | |
| Rewind | not run | A rewind can be driven headless with `--resume --resume-session-at <entry>`, which `chats.py` uses; whether the hooks or the transcript show the dropped turn is untested. |

**Sessions.** As given, not given or not run, with the field name.

| Question | Fork | Resume | Compaction |
|---|---|---|---|
| The hook input names the parent session | not run | not run | not run |
| Turn or prompt ids show a missed turn | not run | not run | not run |
| Where the model's name comes from | not run | not run | not run |

Known from the refused runs, for the run that follows: every hook input gave `session_id`, `transcript_path`, `cwd` and `hook_event_name`, and every one after the prompt gave `prompt_id`, a random UUID with no order, so it cannot show a missed turn by itself. MessageDisplay gave `turn_id`, `message_id`, `index`, `final` and `delta`. SessionStart gave `source` (`startup`) and no `model` field. The transcript's prompt entries carry `turnPosition.promptIndex` and `turnPosition.turnIndex`, counters a gap could show, and its assistant entries `message.model`. Stop's own input was not seen.

**Data.** Every prompt was synthetic and scripted, in throwaway projects under a temporary folder outside the repository. The payloads were deleted after `compare.py` read them; none is committed. The client wrote its own transcripts of the refused throwaway sessions under `~/.claude/projects/` and listed the folders in `~/.claude.json`, as it does for any folder; the owner's settings were not edited, so these are left for `claude purge`.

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
artifacts = [{ path = "spikes/clients/compare.py" },
             { path = "spikes/clients/probe_hook.py" },
             { path = "spikes/clients/chats.py" },
             { path = "spikes/clients/test_compare.py" },
             { path = "development/epics/epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md", section = "Result" }]
checks = [{ command = "python3 -B -m unittest discover -s spikes/clients -p test_compare.py -v", by = "local" },
          { command = "python3 -B spikes/clients/chats.py --root <temporary folder> --only tool", by = "local" },
          { command = "python3 -B spikes/clients/compare.py --runs <temporary folder>", by = "local" }]
captured = []

[[claim]]
id = "rule-19-02-sessions"
says = "Whether hooks name a parent, show missed turns and give the model's name is recorded."
artifacts = [{ path = "spikes/clients/compare.py" },
             { path = "spikes/clients/chats.py" },
             { path = "development/epics/epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md", section = "Result" }]
checks = [{ command = "python3 -B -m unittest discover -s spikes/clients -p test_compare.py -v", by = "local" }]
captured = []

[[claim]]
id = "rule-19-01"
says = "No real conversation is captured, and no payload is committed."
artifacts = [{ path = "spikes/clients/chats.py" },
             { path = "spikes/clients/probe_hook.py" },
             { path = "spikes/clients/README.md" }]
checks = [{ command = "python3 -B -m unittest discover -s spikes/clients -p test_compare.py -v", by = "local" }]
captured = []
```
