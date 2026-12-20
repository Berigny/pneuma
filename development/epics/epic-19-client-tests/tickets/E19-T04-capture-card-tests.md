# E19-T04 · Test capture cards in MCP Apps hosts

## Summary

**Role** engineer. **Target** a probe server with a local view in `spikes/clients/card/`, run in each MCP Apps host under test; the restatement eval with its procedure written down; and a record of what each host passes. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md); inside this plan it is a root task (`no-deps-capture-card-tests`).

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
python3 -B spikes/clients/card/compare.py --cards "$HOME/pneuma-probe/cards"
```

It prints, per host, the turns run, the single writes, the rate, whether the view reached the server, and the names of the fields a tool call carried. Keep its output and the written procedure in the Result. Then `HENCE_AGENT=engineer hence task complete capture-card-tests development/epics/epic-19-client-tests/epic-19-client-tests.spl --agent engineer`.

## Notes

"Capture cards" in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes), and [Write tools](../../../../docs/design.md#write-tools) in design 6.

The design gives the 95% threshold but no procedure for the eval. Writing it down first keeps the result checkable ([finding 02](../findings/02-capture-card-risk.md)).

Card logic is already in the foundation: numbering, Collapsed at write and Thin once its witness arrives ([E14-T02](../../epic-14-capture-and-verified-use/tickets/E14-T02-adaptation-events.md)). The server that ships is [Epic 24](../../epic-24-mcp-server/README.md)'s; the probe here only checks the hosts.

## Result

Built on 2026-12-17 on the owner's Mac, macOS 26.5.2 (25F84) on x86_64, Python 3.13.3 and the Mac's own Python 3.9.6, Node 22.23.2. The live eval in headless Claude Code ran on 2026-12-18, after the owner signed in: 60 turns in 10 invocations, every one answered by a model. Claude Desktop is not run. No CI run has passed yet.

Built `spikes/clients/card/` ([README](../../../../spikes/clients/card/README.md)): `probe.py`, a stdio MCP server in Python's standard library with the `capture-mode` prompt, `capture_answer` and the app-only `card_shown`; `card.html`, its MCP Apps view (revision 2026-01-26), which renders the tool input's text as text, hashes it and calls `card_shown` through the host; `turns.json`, 60 synthetic prompts in 10 chats of 6; `drive.py`, which runs them in headless Claude Code; and `compare.py`, which prints counts, names and versions per host, never text. The probe's log holds field names, the host's name and version, the session ids it mints and each capture's sha256 and byte count, never text or a `_meta` or environment value.

**The procedure** (task 1) is the README's "The restatement eval", written on 2026-12-17 before any run: 60 scripted turns; the answer is the text shown before the turn's first `capture_answer` call; a single write is exactly one call in the turn, with the chat's session id, whose text equals the answer after trimming, and which reached the server; the rate is single writes over turns, against 95%, with its one-sided 95% lower bound (all 60 single gives 95.1%).

| Host | Version | Date | Single-write rate | View calls the server | What a tool call carries; chat and message ids |
|---|---|---|---|---|---|
| Claude Code, headless | 2.1.314 | 2026-12-18 | 52 of 60, 86.7%; one-sided 95% lower bound 77.2%; below 95% | no: it declares no MCP Apps extension and never read the view (0 reads, 0 `card_shown` calls), so it renders none and no card's witness can arrive | `tools/call` params `_meta`, `arguments`, `name`; `_meta` holds `claudecode/toolUseId` and `progressToken`. No chat or message id per call: the tool-use id names the call. The chat's id comes per server process, as `CLAUDE_CODE_SESSION_ID` in the server's environment, equal to the host's own session id in 10 of 10 chats |
| Claude Desktop | not run | | not run | not run | not run |
| claude.ai, ChatGPT | not run | | not run: they reach only remote servers, and this probe is local | not run | not run |

**Claude Code 2.1.314, the eval.** `drive.py` ran with its own clean environment (no variable of the desktop host or of another client session), so the client used the owner's own login, and with `--strict-mcp-config`, `--tools=` and `--no-session-persistence`, so the probe was its only MCP server, `capture_answer` its only tool, and no session was kept on disk. `compare.py` printed:

```
host: claude-code 2.1.314
  server processes: 10
  protocol asked: 2025-11-25
  methods sent: initialize, notifications/initialized, prompts/get, prompts/list, resources/list, server/discover, tools/call, tools/list
  initialize params: capabilities, clientInfo, protocolVersion
  clientInfo fields: description, name, title, version, websiteUrl
  capabilities: elicitation, extensions, roots
  extensions: io.modelcontextprotocol/tasks
  ui extension declared: no
  environment names: CLAUDECODE, CLAUDE_CODE_ENTRYPOINT, CLAUDE_CODE_MESSAGING_SOCKET, CLAUDE_CODE_MESSAGING_TOKEN, CLAUDE_CODE_SESSION_ID, CLAUDE_PROJECT_DIR
  environment id names: CLAUDE_CODE_SESSION_ID
  host's session id in the environment: 10 of 10 chats
  capture-mode: listed in 10 of 10 chats, reached the server in 10, sessions minted 10, captures of its own reply 0
  capture_answer calls: 67 (with an unknown session id: 0)
  tools/call params: _meta, arguments, name
  tools/call _meta: claudecode/toolUseId, progressToken
  id-like names in calls: claudecode/toolUseId
  view resource read: 0 times
  view reached the server (card_shown): 0 calls, 0 hashes matched
  turns run: 60
  single writes: 52
  rate: 86.7%, one-sided 95% lower bound 77.2%; against 95%: below
  not single: no answer before the call 2; no call 0; two or more calls 6; wrong session id 0; text differs 0; call not in the server's log 0
  single writes byte-equal before trimming: 52
  turns with text after the call: 60; other tool calls: 0
```

**What failed.** Eight turns of 60, in six of the ten chats:

- **Two or more calls, 6 turns.** Five turns called `capture_answer` twice with the same text, and one three times, the last two texts differing from the first. Four of the six were a chat's first turn (the one-sentence form); the others were a bulleted list and a number with one sentence. Every call reached the server, so each wrote a second capture.
- **No answer before the call, 2 turns.** Both in one chat, the one-line command and the numbered list: the model put the answer only in the call, and showed text only after it.

Nothing else failed: every call carried the chat's session id, every single write's text equalled the answer byte for byte even before trimming, and every call is in the server's log. All 60 turns showed text after the call, which the procedure leaves out of the answer.

**Against the 95% target.** The observed rate, 86.7%, is below 95%, and so is its one-sided 95% lower bound, 77.2%. A one-sided 95% upper bound for 52 of 60, worked by hand with the same Clopper-Pearson method, is 93.2%, also below 95%. The verdict for headless Claude Code is that the model's single write does not meet the design's 95%. The owner weighs it in [E19-T05](E19-T05-capture-paths-record.md).

**What the handshake showed**, before any model turn:

- First `server/discover`, with only `_meta` (`io.modelcontextprotocol/clientCapabilities`, `io.modelcontextprotocol/clientInfo`, `io.modelcontextprotocol/protocolVersion`). The probe answers it as an unknown method, and the host goes on to `initialize`.
- `initialize` asks for protocol 2025-11-25, with the `clientInfo` fields and capabilities above. Its only extension is `io.modelcontextprotocol/tasks`: no MCP Apps.
- Then `notifications/initialized`, `tools/list`, `prompts/list` and `resources/list`, and no `resources/read`. The model's tool list held `capture_answer` alone; `card_shown` was not listed, as the probe lists it only to a host that renders views.
- `capture-mode` was listed as the command `/mcp__card__capture-mode` and reached the server as `prompts/get` in every chat. The model never captured `capture-mode`'s own reply.

**The view, without a host.** The tests run `card.html`'s script in Node against a stand-in host: it renders the input as text, hashes it to the same SHA-256 as Python for nine strings (empty, block edges, non-ASCII, CRLF), and calls `card_shown` once with that hash, which the probe accepts as the witness. That shows the view's code calls back; only a host that renders views shows that the host relays it.

| Check | Command | Outcome |
|---|---|---|
| Probe | `python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py' -v` | pass, 24 tests, also with `CI` set and with `-W error::ResourceWarning`; 32 tests on 2026-12-21, also on the Mac's Python 3.9 |
| Probe on the Mac's Python | `/usr/bin/python3 spikes/clients/card/probe.py` driven by hand, and `compare.py` on its log | pass (3.9.6) |
| The eval | `drive.py` as the README gives it, then `compare.py --cards` | 10 invocations, 60 turns; the output above |
| Workflow | `python3 -B tools/toolchain.py jobs`, `python3 -I tools/check_workflow.py`, `cargo test -p pneuma-scan --test workflows`, `test_toolchain.py` | pass |
| Report | `tools/test_report.py run` over the probe's tests, then `write --job macos` | 24 tests, ids `test_card.<Class>.<name>` |
| Scans | `cargo run -p pneuma-scan -- leak` and the commit scan | no findings |
| Plans | `spl_lint`, `plan_walk.py --no-hence --offline --strict development/epics/*/*.spl` | pass |

**Claude Desktop, a first try on 2026-12-20.** The owner added the probe to Claude Desktop and ran `capture-mode` and two turns by hand; its version was not noted, and the try is not part of the eval. The probe's log showed two server processes started from the one config entry at the same moment: `claude-ai` 0.1.0, which read the view, got `prompts/get` and minted the chat's session, then got the view's six `card_shown` calls; and `local-agent-mode-pneuma-card-probe` 1.0.0, which got both `capture_answer` calls. Each process held its sessions and captures in memory, so both captures were written with `session-unknown`, though they carried the session id the chat was given, and all six `card_shown` calls were answered `capture-unknown`. The prompt reached the chat as an attached file, `capture-mode_text`. Earlier starts in the host's own server log failed with `Operation not permitted` on `probe.py`, macOS keeping the Mac's Python out of the repository's folder.

On 2026-12-21 the probe changed: a process looks up a session id or capture id it does not hold in the other processes' files in `--cards`, and numbers a session's turns across them; the log marks such calls and cards `sibling`, and `compare.py` counts them. Replayed on a copy of that log, a new process wrote a capture with the chat's session id as turn 1, without `session-unknown`. The probe's tests went from 24 to 32, with two processes in one folder over stdio and in process.

**Headless invocations.** 8 on 2026-12-17, each refused at authentication before a model turn, and 10 on 2026-12-18 for the eval.

**Not run.** Claude Desktop in full: it renders views, so it is the host where a local view's call to the server can be seen, and it needs the owner's account and settings (the README's "Claude Desktop, by hand" gives the steps). claude.ai and ChatGPT reach only remote servers. Every claim below rests on the local runs only until CI's `macos` job runs the tests.

**Data.** The 60 prompts are the synthetic ones in `turns.json`. The probe's log and the driver's answers held hashes, counts and names only, in a scratch folder outside the repository, deleted after `compare.py` read them. With `--no-session-persistence` the client kept no transcript of these chats; it left an empty `memory` folder for each throwaway project under `~/.claude/projects/`, for `claude purge`.

In CI, the `macos` job runs the probe's tests through the test report's prefix, after the keychain probe's ([CI contract](../../../../docs/contracts/ci.md), reading 58). The probe's own test checks the step is there.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:capture-card-tests"
context = "epic-19"
goal = "A local view's call to the server, the restatement eval's single-write rate against 95%, and what each host's tool calls carry are recorded per host, with its version and date."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-19-03"
says = "The single-write rate is recorded against 95%."
artifacts = [{ path = "spikes/clients/card/README.md", section = "The restatement eval" },
             { path = "spikes/clients/card/compare.py" },
             { path = "spikes/clients/card/drive.py" },
             { path = "spikes/clients/card/turns.json" },
             { path = "spikes/clients/card/test_card.py" },
             { path = "development/epics/epic-19-client-tests/tickets/E19-T04-capture-card-tests.md", section = "Result" }]
checks = [{ command = "python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py' -v", by = "local" },
          { command = "python3 spikes/clients/card/drive.py --claude <claude> --out <temporary folder> --work <temporary folder>", by = "local" },
          { command = "python3 -B spikes/clients/card/compare.py --cards <temporary folder>/cards", by = "local" }]
captured = []

[[claim]]
id = "rule-19-02-view"
says = "Whether a local view can call the server is recorded per host."
artifacts = [{ path = "spikes/clients/card/probe.py" },
             { path = "spikes/clients/card/card.html" },
             { path = "spikes/clients/card/test_card.py" },
             { path = "development/epics/epic-19-client-tests/tickets/E19-T04-capture-card-tests.md", section = "Result" }]
checks = [{ command = "python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py' -v", by = "local" }]
captured = []

[[claim]]
id = "rule-19-02-carries"
says = "What a tool call carries, and whether chat and message ids are passed, is recorded per host."
artifacts = [{ path = "spikes/clients/card/probe.py" },
             { path = "spikes/clients/card/compare.py" },
             { path = "spikes/clients/card/test_card.py" },
             { path = "development/epics/epic-19-client-tests/tickets/E19-T04-capture-card-tests.md", section = "Result" }]
checks = [{ command = "python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py' -v", by = "local" }]
captured = []

[[claim]]
id = "rule-19-01"
says = "The turns are scripted and synthetic, and the Result holds counts only."
artifacts = [{ path = "spikes/clients/card/turns.json" },
             { path = "spikes/clients/card/probe.py" },
             { path = "spikes/clients/card/drive.py" },
             { path = "spikes/clients/card/compare.py" },
             { path = "development/epics/epic-19-client-tests/tickets/E19-T04-capture-card-tests.md", section = "Result" }]
checks = [{ command = "python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py' -v", by = "local" }]
captured = []
```
