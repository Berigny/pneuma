# Client probe: Claude Code hooks against Stop's message

The probe, the scripted chats and the compare script of [E19-T01](../../development/epics/epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md). They test what design 6 ([copy per client](../../docs/design.md#copy-per-client)) asks of the Claude Code plugin: the prompt, the displayed text as witness, tool use, Stop's message and the model, and what the hooks say about where a session came from. Outside the workspace; standard-library Python only. `card/` belongs to [E19-T04](../../development/epics/epic-19-client-tests/tickets/E19-T04-capture-card-tests.md).

| File | What it does |
|---|---|
| `probe_hook.py` | A command hook. Writes each hook input, with its arrival time, to `$PNEUMA_PROBE_OUT/<run>/`. `PNEUMA_PROBE_BLOCK_STOP=1` blocks a turn's first Stop, so the client sends a second; `PNEUMA_PROBE_OFF=1` writes nothing, as a lost hook would. |
| `chats.py` | The scripted chats, one throwaway project each, run with headless Claude Code (`claude -p`). Installs the probe in that project's own `.claude/settings.json`. |
| `compare.py` | Reads the payloads and the transcripts the hooks name, and reports per Stop whether the displayed text equals Stop's message, raw and after the witness normalisation, with hook timings, field names and the counts that show missed turns, rewinds and copied history. |
| `test_compare.py` | Tests of all three on synthetic payloads. CI's `vectors` job runs them ([ci.md](../../docs/contracts/ci.md), reading 57). |

## The scripted chats

| Chat | Steps | What it checks |
|---|---|---|
| `plain` | a start, then a resume | Display against Stop on plain text, then on a list and a fenced code block |
| `tool` | a start with the Read tool allowed | A turn with a tool call: the tool events, and which message Stop names |
| `repeat-stop` | a start with the first Stop blocked | A repeated Stop in one turn, and whether the block's reason arrives as a prompt |
| `automated` | a start with a background command | Whether the client's own follow-up turn, when the command ends, can be told from the person's prompt |
| `rewind` | a start, a resume, then a resume at the end of the first turn (`--resume-session-at`) | A rewind in print mode, and whether the hooks or the transcript show the dropped turn |
| `lineage` | a start, a resume, a fork (`--fork-session`), a continue (`--continue`), a compaction (`/compact`) and a turn after it | Whether the hook input names a parent session, and where the model's name comes from |
| `gap` | a start with the probe off, then a resume | Whether a turn the probe missed can be seen from ids |

Every prompt is synthetic and fixed in `chats.py`: 16 invocations in all.

## Running it

On the owner's Mac, with Claude Code logged in (`claude auth status`, then a headless call that does not answer "Not logged in"), from the repository root:

```sh
sw_vers -productVersion
claude --version
python3 -B spikes/clients/chats.py --root "$HOME/pneuma-probe/claude-code"
python3 -B spikes/clients/compare.py --runs "$HOME/pneuma-probe/claude-code"
rm -r "$HOME/pneuma-probe/claude-code"
```

`--root` must be outside every Git work tree; `chats.py` refuses one inside. The client runs with a clean environment (no variable of a host or another client session), with `--setting-sources project`, so the person's own settings, hooks and plugins take no part, and with `--strict-mcp-config`, so no MCP server starts. The client still writes its own session transcripts for the throwaway projects under `~/.claude/projects/` and lists them in `~/.claude.json`, as it does for any folder; `claude purge <project path>` removes them.

`compare.py` writes ids, counts, byte counts, enum values, field names and the first differing byte offset, never a prompt, a reply or a tool's text. Its lines:

- `run`: the events the probe caught in one step.
- `stop`: one per Stop or StopFailure: the displayed message it is compared with (the last one whose final flush arrived before it, for the same prompt id), whether that message arrived whole, `raw` and `witness` (`equal` or `differ@<byte offset>`), `after_display_ms` (Stop's arrival after the display's last flush) and `before_exit_ms` (Stop's arrival before the client exited).
- `answer`: the client's own JSON answer (`result`) against the last Stop's message.
- `fields`: each hook event's field names over all runs; `values`: the enum values some fields took (the model field only as `given`).
- `transcript` and `origins`: per session, the transcript's prompts, those the probe missed, the range of the client's prompt index (`turnPosition.promptIndex`, counted per process) and of its turn index (`turnPosition.turnIndex`, counted per session) with their gaps, turn numbers that two prompts share, prompts that share a parent entry, entries with two or more children (where a rewind branches), entries carrying another session's id, entries whose uuid is also in another transcript the probe saw (copied history) with the sessions holding them, field names that name a parent or a fork, and the prompt-origin values.
- `latency`: `pass` when every Stop arrived before the client exited and within 2,000 ms of the displayed text's last flush.
