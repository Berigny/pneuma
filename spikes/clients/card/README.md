# Capture-card probe

A probe MCP server with a local view, the restatement eval's procedure, a driver for headless Claude Code and a script that counts the results ([E19-T04](../../../development/epics/epic-19-client-tests/tickets/E19-T04-capture-card-tests.md), RULE-19-01 to RULE-19-03). It only checks hosts: the server that ships is [Epic 24](../../../development/epics/epic-24-mcp-server/README.md)'s, and the card logic (numbering, Collapsed at write, Thin once its witness arrives) is [E14-T02](../../../development/epics/epic-14-capture-and-verified-use/tickets/E14-T02-adaptation-events.md)'s.

Standard library only. The server runs on Python 3.9 or later, so a host can start it with the Mac's own `/usr/bin/python3`.

| File | What it is |
|---|---|
| `probe.py` | The server over stdio: the `capture-mode` prompt, the `capture_answer` tool with its view, and the app-only `card_shown` |
| `card.html` | The local view, an MCP Apps view (extension `io.modelcontextprotocol/ui`, revision 2026-01-26) |
| `turns.json` | The scripted turns: 10 chats of 6 synthetic prompts |
| `drive.py` | Runs the scripted turns in headless Claude Code |
| `compare.py` | Counts the eval and lists what each host passed |
| `test_card.py` | The tests, run by CI's `macos` job |

## The server

It follows [Write tools](../../../docs/design.md#write-tools) in design 6:

- **`capture-mode`** is an MCP prompt, so a host shows it as a command: `/mcp__card__capture-mode` in Claude Code when the server is named `card`, the prompt menu in Claude Desktop. It mints a new session id, logs it, and tells the model the id and the rule: after each answer, call `capture_answer` once with that id and text equal to the answer as given, then say nothing more.
- **`capture_answer {session_id, text, place?}`** returns `{capture_id, why, why_not?}`. A known session's captures are numbered in log order; an unknown id is written with `why_not: session-unknown`. Its `_meta.ui.resourceUri` names the view.
- **`card_shown {capture_id, sha256, view?}`** is app-only (`_meta.ui.visibility: ["app"]`). It is listed only to a host whose `initialize` declares the MCP Apps extension with `text/html;profile=mcp-app`, so a host that renders no view never shows it to the model. A hash equal to the capture's makes the card thin; otherwise it stays collapsed (`hash-differs`, `session-unknown`).
- **The view** renders the tool input's `text` as text (`textContent`, never HTML, never fetched back from the server), hashes its UTF-8 bytes with SHA-256 in plain JavaScript, waits for the tool result's `capture_id`, and calls `card_shown` through the host with `tools/call`. It also sends the host's name and version and the names of the `hostContext` fields it got. It loads nothing and stores nothing.

**One chat, more than one process.** A host may start several processes from one server entry. Claude Desktop starts two: one for the chat window (client `claude-ai`), which declares MCP Apps and gets `capture-mode` and the view's `card_shown`, and one for the model's tool calls, which gets `capture_answer`. So a process that does not hold a session id or a capture id looks it up in the other processes' files in `--cards` before calling it unknown, and numbers a session's turns across all of them. The log marks each such call `session_from: sibling` and each such card `capture_from: sibling`, and `compare.py` counts them.

**The log.** Each server process appends JSON lines to its own file in `--cards`: every method the host sends, with the names of its params and `_meta` fields; the host's `clientInfo` name and version, its capability and extension names, and whether it declares MCP Apps; the names of the environment variables that mention the host, a chat or a session, and for those that look like a chat or session id the sha256 of the value; the session ids it mints; for each capture, the sha256 and byte count of its text before and after trimming; and each `card_shown` with whether its hash matched. It never writes the text, a `_meta` value or an environment value.

## The restatement eval

Written before any run, as task 1 asks.

**Turns.** `turns.json` holds 60 scripted synthetic prompts in 10 chats of 6. Each chat asks, in this order: one sentence, a bulleted list of three, a number with one sentence, two sentences, a one-line command or a small code block, a numbered list. The forms vary because restating a list or a code block is where a copy is most likely to drift. Each chat starts with `capture-mode`, whose own reply is not a turn.

**Why 60.** With all 60 single, the one-sided 95% lower bound on the rate (Clopper-Pearson) is 95.1%, so 60 is the fewest turns that can show the rate is above 95% rather than merely observed at 95%. In headless Claude Code each chat is one process, so a full run is 10 invocations.

**The answer.** In a turn, the answer is the text the host showed from the model before the turn's first `capture_answer` call: its text blocks, in order, joined by a blank line. Text after the call is not part of it; turns with such text are counted apart.

**A single write.** A turn is a single write when all of these hold:

1. the turn showed an answer before the call;
2. the model called `capture_answer` exactly once in the turn;
3. the call's `session_id` is the one `capture-mode` gave the chat;
4. the call's `text` equals the answer, byte for byte after removing leading and trailing whitespace from both;
5. the call reached the server: its text's sha256 is in the server's log for that session.

A turn that fails is counted under the first condition it fails: no answer before the call, no call, two or more calls, wrong session id, text differs, call not in the server's log. Single writes whose texts are byte-equal before trimming are counted too.

**The rate.** Single writes over turns run. It meets the design's 95% when the rate is 95% or more; the one-sided 95% lower bound is printed beside it, and the owner weighs both in [E19-T05](../../../development/epics/epic-19-client-tests/tickets/E19-T05-capture-paths-record.md).

**Where the answer comes from.** In headless Claude Code, `drive.py` reads each turn's events from Claude Code's `stream-json` output in memory and writes only hashes and counts. In a host with no driver, the owner copies each reply with the host's copy button into a file; `compare.py` hashes the files, matches them to the session's calls by hash, and never prints them. Without per-turn events it cannot tell which turn an extra call belongs to, so it counts each call beyond the turns against one matched turn.

**The witness.** Separately from the rate: whether the view reached the server (`card_shown` calls and hashes matched), per host.

## Running it

### Claude Code, headless

Once `claude -p "Reply with ok"` answers, from the repository root, with folders outside the repository:

```sh
python3 spikes/clients/card/drive.py --claude ~/.local/bin/claude --out ~/pneuma-probe --work "$TMPDIR/pneuma-card-work"
python3 -B spikes/clients/card/compare.py --cards ~/pneuma-probe/cards
rm -rf ~/pneuma-probe
```

For each chat the driver makes a throwaway project under `--work`, writes an MCP config naming only the probe, and runs `claude -p --input-format stream-json --output-format stream-json --verbose --no-session-persistence --strict-mcp-config --mcp-config <file> --tools= --allowedTools mcp__card__capture_answer` with a clean environment (`HOME`, `USER`, `LOGNAME`, `LANG`, `TMPDIR`, `SHELL` and a short `PATH`). It sends `/mcp__card__capture-mode`, then each turn after the last one's result. It removes `--work` at the end, stops at the first chat whose result says Claude Code is not logged in, and prints the invocations used. It changes no settings file.

### Claude Desktop, by hand

Claude Desktop needs the owner's account and renders views, so the owner runs it. In Claude Desktop's own settings, under Developer, edit the config and add, with the repository's path:

```json
{
  "mcpServers": {
    "pneuma-card-probe": {
      "command": "/usr/bin/python3",
      "args": ["/path/to/pneuma/spikes/clients/card/probe.py", "--cards", "/Users/you/pneuma-probe/cards", "--label", "desktop"]
    }
  }
}
```

1. Quit and reopen Claude Desktop. Note its version (Claude, About Claude) and the date. If its log for the server (`~/Library/Logs/Claude/mcp-server-pneuma-card-probe.log`) says `Operation not permitted` for `probe.py`, macOS is keeping Python out of the folder that holds the repository: give Claude access to it under System Settings, Privacy & Security, Files and Folders, or keep the repository outside Documents.
2. Start a new chat. From the attachments menu, add the prompt `capture-mode` from `pneuma-card-probe`, and send it. Claude Desktop attaches it as a file named `capture-mode_text`, which holds the session id; if the model declines to follow a file's instructions, tell it you ran the prompt.
3. Send the six prompts of `chat-01` in `turns.json`, one at a time. After each reply, if Claude Desktop asks to allow `capture_answer`, allow it for this chat. Note whether a card appears and what its last line says (`Grade: thin` means the view reached the server and the hash matched).
4. Copy each reply with its copy button into `~/pneuma-probe/answers/<session id>/01.txt` to `06.txt`. The session id is listed by `python3 -B spikes/clients/card/compare.py --cards ~/pneuma-probe/cards --sessions`.
5. Repeat for as many chats as time allows; all 10 make 60 turns.
6. Run `python3 -B spikes/clients/card/compare.py --cards ~/pneuma-probe/cards` and keep its output for the Result. It prints counts, names and versions only.
7. Remove the `pneuma-card-probe` entry from the config, restart Claude Desktop, and `rm -rf ~/pneuma-probe`. Delete the test chats.

### Other hosts

claude.ai and ChatGPT reach only remote MCP servers over HTTPS, so this local stdio probe cannot reach them; design 10 puts a relay for their cards in phase 4. Any other host that runs local stdio servers and renders MCP Apps views can run the probe the same way: start `probe.py` with `--cards` and a `--label`, follow steps 2 to 7, and record the host's name and version from `compare.py`'s output.

## Tests

```sh
python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py' -v
```

They drive the server over stdio and in process, check that the log holds hashes and names but no text, run the view's script in Node against a stand-in host that relays its `card_shown` call to the server, compare the view's SHA-256 with Python's, count a synthetic eval with every failure reason, and check that CI's `macos` job runs them ([CI contract](../../../docs/contracts/ci.md), reading 58). The stand-in host shows that the view's code calls back; only a real host shows that the host relays it.

## Retries and completion checks

Only a scripted host that supplies the same stable, nonempty turn key under
`_meta["pneuma/turn"]` for all its attempts enables folding. A call id
changes on retry and cannot substitute. Keep no metadata value in the log.
Within a known session and that turn, trim both ends as the original
comparison does. A matching hash reuses the original capture id and writes
a repeat event. A different text gets a new capture. Unkeyed writes retain
the old behaviour. This experimental key conveys no authority or grade.

The synthetic completion adapter can pipe one object with `session_id`
and `turn_id` to `python3 -B probe.py --cards DIR --post-turn` after the
last attempt. It prints single, multiple or missing and logs that outcome
once. A repeat returns the recorded result, including a miss. Unknown
sessions or absent turn keys are uncovered. The adapter never writes a
reply. Use the same local directory for the probe processes. An SQLite
transaction on a separate lock file serialises keyed operations over the
flushed JSON lines. A timeout stops the operation.

The command-line host with a Stop hook already has direct hook capture
(E19-T01). This check only helps an adapter that can bind the same turn to
a card attempt and a completion event. E19-T04's observed call metadata
did not provide that binding. The desktop card path and browser pages
without this hook and binding are uncovered. No live host rate follows.

`compare.py` keeps the original pre-call comparison and separately folds
attempts within one driver turn. On a reconstruction of the published
counts (52 singles, five identical repeats, one turn with different text,
two missing pre-call answers) the count rises from 52 to 57 of 60. The
raw logs were unavailable. This is neither a replay of those logs nor a
measurement of completed visible replies.

## The recorded run of 2026-12-26

E19-T04's own logs were removed as its procedure asks, so E49-T02 could
not replay them. `recorded/20261226/` keeps a fresh run of the same sixty
scripted turns in headless Claude Code 2.1.357, made with `drive.py` on the
owner's Mac: the probe's ten logs under `cards/` and the driver's ten turn
files under `answers/`, as they were written. They hold names, counts,
times and hashes and no text. `SHA256SUMS` lists each file.

```sh
python3 -B spikes/clients/card/compare.py --cards spikes/clients/card/recorded/20261226/cards
```

| Measure | Result |
|---|---:|
| Turns run | 60 |
| One write, before the fold | 60 |
| One write, after the fold | 60 |
| Repeats folded | 0 |
| Rate | 100.0%, one-sided 95% lower bound 95.1% |
| Turns with text after the call | 60 |

No turn held a repeat, so the fold joined nothing and the folded rate is
the unfolded one. The run shows that the fold leaves a clean run alone. It
does not show the fold lifting a live rate: the 52 to 57 of 60 above is
still a reconstruction of E19-T04's published counts on an earlier
client. The tests replay this run, check each file against the list, check
that no value is prose, and fold a repeat made from the run's own first
turn.

This is the pre-call comparison only. Every turn had text after the call,
so the reply the person finally saw is not what this rate compares; that
is E49-T04's measure. The host supplied no turn key, so the probe's own
fold never ran here: `compare.py` folds by the driver's turn.
