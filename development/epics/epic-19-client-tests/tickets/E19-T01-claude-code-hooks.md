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

- [x] RULE-19-01 and RULE-19-02. Every check recorded with the client version.
- [x] RULE-19-02. Byte equality of displayed text and Stop's message is recorded per scripted turn, raw and after the witness normalisation.
- [x] RULE-19-02. Hook latency, automated prompts, repeated Stops and rewinds each have pass, fail or not run.
- [x] RULE-19-01. No real conversation is captured, and no payload is committed.
- [x] RULE-19-02. For a fork, a resume and a compaction, whether the hook names a parent is recorded, with whether missed turns can be seen and where the model's name comes from.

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

Run on the owner's Mac on 2026-12-18, after the owner signed in. The scripted chats ran in full: 16 headless invocations, every one answered by a model. No CI run has passed yet.

**Versions.** Claude Code 2.1.314 (`claude --version`), macOS 26.5.2 (25F84) on an Intel Mac (x86_64), Python 3.13.3. Checked on 2026-12-18.

**What was built.** In [`spikes/clients/`](../../../../spikes/clients/README.md), outside the workspace: `probe_hook.py`, a command hook that writes each hook input with its arrival time to a folder outside the repository, can block a turn's first Stop (the repeated Stop) and can write nothing (a lost hook); `chats.py`, seven scripted synthetic chats in 16 headless invocations, each in its own throwaway project with the probe in that project's `.claude/settings.json`, covering plain turns, a tool call, a repeated Stop, an automated follow-up, a rewind, a resume, a fork, a continue, a compaction and a missed turn; and `compare.py`, which reports per Stop the displayed text (the MessageDisplay hook's deltas) against Stop's `last_assistant_message`, raw and after the witness normalisation, with timings, field names and transcript counts, and writes no chat text. Its normalisation is checked against `spikes/vectors/match/normalise.json`. CI's `vectors` job runs its tests ([CI contract](../../../../docs/contracts/ci.md), reading 57).

**How it ran.** `chats.py` starts the client with its own clean environment (no variable of the desktop host or of another client session) and `--setting-sources project --strict-mcp-config`, so the client used the owner's own login and nothing of the owner's settings, hooks, plugins or MCP servers. The first attempt, on 2026-12-17, was refused at authentication before any model answered (three invocations, StopFailure `authentication_failed`); this run followed the owner's sign-in. The throwaway projects and the payloads were in a scratch folder outside every Git work tree, deleted after `compare.py` read them.

**The live run changed `compare.py`.** Its transcript line counted prompts that share a parent entry, which missed the rewind (the dropped prompt hangs from a later system entry than the new one), and it read the client's prompt index, which the client counts per process (0 in every invocation). It now also gives the turn index (`turnPosition.turnIndex`, counted per session), its gaps, turn numbers two prompts share, entries with two or more children (where a rewind branches), and entries whose uuid is also in another transcript the probe saw, with the sessions holding them (copied history). Three tests cover them (`test_compare.py`, 26 in all).

**Displayed text against Stop's message, per scripted turn.** 14 of the 16 invocations had a Stop: the compaction step has none and the missed-turn step's hooks were off by design. Two turns gave two Stops each, 16 Stops in all. Each Stop is compared with the displayed message before it, for the same prompt id, whose final flush had arrived.

| Step | Stop | Bytes | Displayed whole | Raw | After the witness normalisation | After the display's last flush | Before the client exited |
|---|---|---|---|---|---|---|---|
| plain p1 | 1 | 16 | yes | equal | equal | 103 ms | 1,051 ms |
| plain p2 (a list and a code block) | 1 | 36 | yes | equal | equal | 101 ms | 654 ms |
| tool t1 (Read) | 1 | 18 | yes | equal | equal | 131 ms | 30,415 ms |
| repeat-stop r1 | 1 | 3 | yes | equal | equal | 215 ms | 4,963 ms |
| repeat-stop r1 | 2, `stop_hook_active` true | 137 | yes | equal | equal | 151 ms | 684 ms |
| automated a1 | 1, the person's turn | 7 | yes | equal | equal | 71 ms | 3,776 ms |
| automated a1 | 2, the client's follow-up | 88 | yes | equal | equal | 71 ms | 637 ms |
| rewind e1 | 1 | 3 | yes | equal | equal | 82 ms | 1,039 ms |
| rewind e2 | 1 | 5 | yes | equal | equal | 109 ms | 730 ms |
| rewind e3 (at the end of e1) | 1 | 4 | yes | equal | equal | 69 ms | 623 ms |
| lineage l1 | 1 | 5 | yes | equal | equal | 120 ms | 1,020 ms |
| lineage l2 (resume) | 1 | 5 | yes | equal | equal | 116 ms | 740 ms |
| lineage l3 (fork) | 1 | 4 | yes | equal | equal | 83 ms | 882 ms |
| lineage l4 (continue) | 1 | 4 | yes | equal | equal | 159 ms | 949 ms |
| lineage l6 (after the compaction) | 1 | 2 | yes | equal | equal | 209 ms | 830 ms |
| gap g2 | 1 | 5 | yes | equal | equal | 75 ms | 671 ms |

In each of the 14 steps the client's own JSON answer (`result`) also equalled the last Stop's message, raw and after the normalisation. No difference was found, so none goes to [E19-T05](E19-T05-capture-paths-record.md) as a question 8 decision.

**Checks.**

| Check | Outcome | What was seen |
|---|---|---|
| Displayed text against Stop's message, byte for byte, per scripted turn, raw | pass | 16 of 16 Stops equal (table above). |
| The same after the witness normalisation | pass | 16 of 16 equal. |
| Hook latency | pass | Every Stop arrived 69 to 215 ms after the displayed text's last flush, within the 2,000 ms bound, and before the client exited (`compare.py`: `latency pass bound_ms=2000`). |
| An automated prompt told from the person's | pass, from the transcript only | The client's follow-up turn, when the background command ended, fired UserPromptSubmit with the same fields as the person's prompt; `source` was not given in any of the 15 UserPromptSubmit inputs. Its prompt text opens with the client's own task-notification markup. The transcript entry for it carries `promptSource` `system` and `turnOrigin` `task_notification`, against `sdk`/`sdk` for every scripted prompt. The Stop before it listed one entry under `background_tasks`. |
| Repeated Stop | pass | Blocking the first Stop made the client continue the same turn: a second Stop with `stop_hook_active` true, the same `prompt_id`, and a MessageDisplay with the same `turn_id` and a new `message_id`. Each Stop's message equalled the display before it. The block's reason fired no UserPromptSubmit; the transcript holds it as a meta entry (`isMeta`) with the turn's prompt id. The continued turn made one Bash call (PreToolUse, PostToolUse). |
| Rewind | pass, from the transcript only | A resume at the end of the first turn (`--resume-session-at`) gave SessionStart `source` `resume`, the same `session_id` and a new `prompt_id`, and no hook field for the dropped turn. The transcript keeps the dropped turn and branches: the new prompt's parent is the first turn's last assistant entry (`branch_points=1`), and its `turnPosition.turnIndex` repeats the dropped turn's (`turn_repeats=1`). |

**Sessions.** As given, not given or not run, with the field name.

| Question | Fork (`--fork-session`) | Resume (`--resume`, and `--continue`) | Compaction (`/compact`) |
|---|---|---|---|
| The hook input names the parent session | not given: SessionStart `source` `fork` with the new `session_id` and no parent field. The transcript names none either (no lineage field, `other_session_entries=0`): it copies the parent's first 17 entries with their `uuid`s, rewritten to the new `sessionId` and to the fork's first `promptId`, so the parent is found only by matching `uuid`s across the project's transcripts (`shared_with`). | given as the same session: `session_id` unchanged, SessionStart `source` `resume`. `--continue` also gave `resume`, and took the project's latest session, which was the fork. | given as the same session: `session_id` unchanged; PreCompact (`trigger` `manual`, `custom_instructions`), PostCompact (`compact_summary`, `trigger`), then SessionStart `source` `compact`. The transcript marks it with a `compact_boundary` system entry whose `parentUuid` is null and whose `logicalParentUuid` names an earlier entry. |
| Turn or prompt ids show a missed turn | not given in the hook input: `prompt_id`, `turn_id` and `message_id` are random UUIDs, and MessageDisplay's `index` counts flushes within a message. given in the transcript: `turnPosition.turnIndex` ran 1 to 4 across the fork with no gap. | given in the transcript: in the gap chat, with the probe off for the first turn, the transcript named by the resumed turn's `transcript_path` held two prompts of which the probe had caught one (`missed=1`), at turn index 1 and 2. `turnPosition.promptIndex` was 0 in every invocation, so it shows nothing across invocations. | given in the transcript: `/compact` fired no UserPromptSubmit and no Stop; its entries are in the transcript (`missed=1`) and took the turn number of the turn before it (`turn_repeats=1`). |
| Where the model's name comes from | the transcript's assistant entries, `message.model`; SessionStart gave no `model` | as for the fork | SessionStart `source` `compact` gave `model`, the only one of 16 SessionStarts that did; otherwise `message.model` in the transcript |

No hook input carried the model's name on a Stop; Stop, PreToolUse and PostToolUse carried `effort.level`. PostModelSwitch never fired, as no chat switched models.

**What `compare.py` printed**, with its per-Stop lines in the table above, its per-step lines left out, and its transcript lines shortened: the chat's name stands for the session id, and fields that were the same on every line are given after the block.

```
fields MessageDisplay cwd,delta,final,hook_event_name,index,message_id,prompt_id,session_id,transcript_path,turn_id
fields PostCompact compact_summary,cwd,hook_event_name,prompt_id,session_id,transcript_path,trigger
fields PostToolUse cwd,duration_ms,effort,effort.level,hook_event_name,permission_mode,prompt_id,session_id,tool_input,tool_input.command,tool_input.description,tool_input.file_path,tool_input.run_in_background,tool_name,tool_response,tool_response.backgroundTaskId,tool_response.file,tool_response.interrupted,tool_response.isImage,tool_response.noOutputExpected,tool_response.stderr,tool_response.stdout,tool_response.type,tool_use_id,transcript_path
fields PreCompact custom_instructions,cwd,hook_event_name,prompt_id,session_id,transcript_path,trigger
fields PreToolUse cwd,effort,effort.level,hook_event_name,permission_mode,prompt_id,session_id,tool_input,tool_input.command,tool_input.description,tool_input.file_path,tool_input.run_in_background,tool_name,tool_use_id,transcript_path
fields SessionEnd cwd,hook_event_name,prompt_id,reason,session_id,transcript_path
fields SessionStart context_tokens,cwd,estimated_cache_write_usd,hook_event_name,model,prompt_cache_likely_expired,prompt_id,seconds_since_last_response,session_id,source,transcript_path
fields Stop background_tasks,cwd,effort,effort.level,hook_event_name,last_assistant_message,permission_mode,prompt_id,session_crons,session_id,stop_hook_active,transcript_path
fields UserPromptSubmit cwd,hook_event_name,permission_mode,prompt,prompt_id,session_id,transcript_path
values SessionStart.source compact=1 fork=1 resume=8 startup=6
values UserPromptSubmit.source not-given=15
values SessionStart.model given=1 not-given=15
values SessionEnd.reason other=15
values PreCompact.trigger manual=1
transcript fork     prompts=2 missed=0 prompt_index=0..0 turn_index=1..4 turn_gaps=0 turn_repeats=0 branch_points=0 other_session_entries=0 shared_entries=17 shared_with=<lineage> lineage_fields=none
transcript tool     prompts=1 missed=0 prompt_index=0..0 turn_index=1..1 turn_gaps=0 turn_repeats=0 branch_points=0 other_session_entries=0 shared_entries=0
transcript automated prompts=2 missed=0 prompt_index=0..0 turn_index=1..2 turn_gaps=0 turn_repeats=0 branch_points=0 other_session_entries=0 shared_entries=0
transcript lineage  prompts=4 missed=1 prompt_index=0..0 turn_index=1..3 turn_gaps=0 turn_repeats=1 branch_points=0 other_session_entries=0 shared_entries=17 shared_with=<fork> lineage_fields=logicalParentUuid
transcript plain    prompts=2 missed=0 prompt_index=0..0 turn_index=1..2 turn_gaps=0 turn_repeats=0 branch_points=0 other_session_entries=0 shared_entries=0
transcript rewind   prompts=3 missed=0 prompt_index=0..0 turn_index=1..2 turn_gaps=0 turn_repeats=1 branch_points=1 other_session_entries=0 shared_entries=0
transcript gap      prompts=2 missed=1 prompt_index=0..0 turn_index=1..2 turn_gaps=0 turn_repeats=0 branch_points=0 other_session_entries=0 shared_entries=0
transcript repeat   prompts=1 missed=0 prompt_index=0..0 turn_index=1..1 turn_gaps=0 turn_repeats=0 branch_points=0 other_session_entries=0 shared_entries=0
latency pass bound_ms=2000
```

Every transcript line also carried `index_gaps=0`, `sharing_parent=0`, `origin_fields=entrypoint,promptSource,turnOrigin,userType` and `model_field=message.model`, and those without a `shared_with` or `lineage_fields` above had `none`. Prompt origins were `sdk/sdk` on every scripted prompt and `system/task_notification` on the automated one; the compaction's three prompt entries carried no origin.

**Data.** Every prompt was synthetic and scripted, in throwaway projects under a scratch folder outside the repository. The payloads were deleted after `compare.py` read them; none is committed, and this Result holds counts, field names, enum values and byte offsets only. The client wrote its own transcripts of the throwaway sessions under `~/.claude/projects/`, as it does for any folder, and `compare.py` read them there; it added no entry for them to `~/.claude.json`. The owner's settings were not edited, so these are left for `claude purge`.

## Closed

Closed on 2026-12-18 on CI run 50218555526 at `cf367bd`, whose `vectors` job ran `test_compare.py` over the compare script that read the live runs. The live runs themselves, 16 headless runs in Claude Code 2.1.314, were run on the owner's Mac and are listed under each claim's `checks`.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:claude-code-hooks"
context = "epic-19"
goal = "Each Claude Code hook check, and what the hooks report about sessions, is recorded with the client version."
commit = "cf367bd8d6297a030d87e0fb19ae0391a0274a15"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-19-02"
says = "Byte equality, latency, automated prompts, repeated Stops and rewinds are recorded."
artifacts = [{ path = "spikes/clients/compare.py", sha256 = "38f8f46f873a4e9499c720304b2dd14ba689386d5249c97045ec4a08ce3fd2b6" },
             { path = "spikes/clients/probe_hook.py", sha256 = "1b8ba78c2b4c791afb68ae8cf27e2d5d2cb6c89e5daf6c270e6ed2233034e4b7" },
             { path = "spikes/clients/chats.py", sha256 = "71138e3780bab8e508241c90758dc52300f8de57064c06bcc505d706dfbe30a4" },
             { path = "spikes/clients/test_compare.py", sha256 = "a56450ea09c106327c4fa4c1ec06415185819adf8680dcc08d544b371a3f52c5" },
             { path = "development/epics/epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md", section = "Result", sha256 = "95cd25aa25ccb6fe251eb359cc7b8e7726da7112e946a13e2e2f781126ef0d0a" }]
checks = [{ command = "python3 -B -m unittest discover -s spikes/clients -p test_compare.py -v", by = "local" },
          { command = "python3 -B spikes/clients/chats.py --root <temporary folder>", by = "local" },
          { command = "python3 -B spikes/clients/compare.py --runs <temporary folder>", by = "local" }]
captured = [{ run = "50218555526", job = "vectors" }]

[[claim]]
id = "rule-19-02-sessions"
says = "Whether hooks name a parent, show missed turns and give the model's name is recorded."
artifacts = [{ path = "spikes/clients/compare.py", sha256 = "38f8f46f873a4e9499c720304b2dd14ba689386d5249c97045ec4a08ce3fd2b6" },
             { path = "spikes/clients/chats.py", sha256 = "71138e3780bab8e508241c90758dc52300f8de57064c06bcc505d706dfbe30a4" },
             { path = "spikes/clients/test_compare.py", sha256 = "a56450ea09c106327c4fa4c1ec06415185819adf8680dcc08d544b371a3f52c5" },
             { path = "development/epics/epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md", section = "Result", sha256 = "95cd25aa25ccb6fe251eb359cc7b8e7726da7112e946a13e2e2f781126ef0d0a" }]
checks = [{ command = "python3 -B -m unittest discover -s spikes/clients -p test_compare.py -v", by = "local" },
          { command = "python3 -B spikes/clients/chats.py --root <temporary folder>", by = "local" },
          { command = "python3 -B spikes/clients/compare.py --runs <temporary folder>", by = "local" }]
captured = [{ run = "50218555526", job = "vectors" }]

[[claim]]
id = "rule-19-01"
says = "No real conversation is captured, and no payload is committed."
artifacts = [{ path = "spikes/clients/chats.py", sha256 = "71138e3780bab8e508241c90758dc52300f8de57064c06bcc505d706dfbe30a4" },
             { path = "spikes/clients/probe_hook.py", sha256 = "1b8ba78c2b4c791afb68ae8cf27e2d5d2cb6c89e5daf6c270e6ed2233034e4b7" },
             { path = "spikes/clients/README.md", sha256 = "553f5864218145ac4a2ff8cb3acb33f319d3abaec3222f25c30652ec154e55f3" }]
checks = [{ command = "python3 -B -m unittest discover -s spikes/clients -p test_compare.py -v", by = "local" }]
captured = [{ run = "50218555526", job = "vectors" }]
```
