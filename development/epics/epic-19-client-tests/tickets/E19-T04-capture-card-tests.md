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

Run on 2026-12-17 on the owner's Mac, macOS 26.5.2 (25F84) on x86_64, Python 3.13.3 and the Mac's own Python 3.9.6, Node 22.23.2, from `main` at `bcbb624` with this change on top, then merged with `main` at `5f899d0`. The live eval is not run: no host turn reached a model. No CI run has passed yet.

Built `spikes/clients/card/` ([README](../../../../spikes/clients/card/README.md)): `probe.py`, a stdio MCP server in Python's standard library with the `capture-mode` prompt, `capture_answer` and the app-only `card_shown`; `card.html`, its MCP Apps view (revision 2026-01-26), which renders the tool input's text as text, hashes it and calls `card_shown` through the host; `turns.json`, 60 synthetic prompts in 10 chats of 6; `drive.py`, which runs them in headless Claude Code; and `compare.py`, which prints counts, names and versions per host, never text. The probe's log holds field names, the host's name and version, the session ids it mints and each capture's sha256 and byte count, never text or a `_meta` or environment value.

**The procedure** (task 1) is the README's "The restatement eval", written before any run: 60 scripted turns; the answer is the text shown before the turn's first `capture_answer` call; a single write is exactly one call in the turn, with the chat's session id, whose text equals the answer after trimming, and which reached the server; the rate is single writes over turns, against 95%, with its one-sided 95% lower bound (all 60 single gives 95.1%).

| Host | Version | Date | Single-write rate | View calls the server | What a tool call carries; chat and message ids |
|---|---|---|---|---|---|
| Claude Code, headless | 2.1.314 | 2026-12-17 | not run: every invocation was refused at authentication (API 401, invalid key), before any model turn; 0 turns, 0 calls | no: it declares no MCP Apps extension and never read the view, so it renders none and no card's witness can arrive | tool call not run. Seen in the handshake: a session id variable in the server's environment (below); none per call observed |
| Claude Desktop | not run | | not run | not run | not run |
| claude.ai, ChatGPT | not run | | not run: they reach only remote servers, and this probe is local | not run | not run |

**Claude Code 2.1.314, what the handshake showed.** The MCP handshake runs before the model is called, so the probe's log of the refused runs still shows what the host sends a stdio server:

- First `server/discover`, with only `_meta` (`io.modelcontextprotocol/clientCapabilities`, `io.modelcontextprotocol/clientInfo`, `io.modelcontextprotocol/protocolVersion`). The probe answers it as an unknown method, and the host goes on to `initialize`.
- `initialize` asks for protocol 2025-11-25, with `clientInfo` fields `description`, `name`, `title`, `version` and `websiteUrl` (`claude-code`, `2.1.314`), and capabilities `elicitation`, `extensions` and `roots`. Its only extension is `io.modelcontextprotocol/tasks`: no MCP Apps.
- Then `notifications/initialized`, `tools/list`, `prompts/list` and `resources/list`, and no `resources/read`. The model's tool list held `capture_answer` alone; `card_shown` was not listed, as the probe lists it only to a host that renders views.
- `capture-mode` was listed as the command `/mcp__card__capture-mode`. Sent in a headless run, it reached the server as `prompts/get` with `name` and `arguments`, and the probe minted a session.
- The server's environment, with Claude Code started in a clean one (`env -i`, as the driver starts it), held `CLAUDECODE`, `CLAUDE_CODE_ENTRYPOINT`, `CLAUDE_CODE_MESSAGING_SOCKET`, `CLAUDE_CODE_MESSAGING_TOKEN`, `CLAUDE_CODE_SESSION_ID` and `CLAUDE_PROJECT_DIR` (names only). So Claude Code passes a session id to each stdio server, per process rather than per call. Whether it equals the chat's own session id was not checked: the probe hashes such values now, and `compare.py` compares the hash with the driver's, but no run has followed.

Headless invocations used: 8, each refused at authentication before a model turn (no model output, no tool call). Logging in is the owner's; after that, the README's "Claude Code, headless" runs the eval in 10 invocations.

**The view, without a host.** The tests run `card.html`'s script in Node against a stand-in host: it renders the input as text, hashes it to the same SHA-256 as Python for nine strings (empty, block edges, non-ASCII, CRLF), and calls `card_shown` once with that hash, which the probe accepts as the witness. That shows the view's code calls back; only a host that renders views shows that the host relays it.

| Check | Command | Outcome |
|---|---|---|
| Probe | `python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py' -v` | pass, 24 tests, also with `CI` set and with `-W error::ResourceWarning` |
| Probe on the Mac's Python | `/usr/bin/python3 spikes/clients/card/probe.py` driven by hand, and `compare.py` on its log | pass (3.9.6) |
| Workflow | `python3 -B tools/toolchain.py jobs`, `python3 -I tools/check_workflow.py`, `cargo test -p pneuma-scan --test workflows`, `test_toolchain.py` | pass |
| Report | `tools/test_report.py run` over the probe's tests, then `write --job macos` | 24 tests, ids `test_card.<Class>.<name>` |
| Scans | `cargo run -p pneuma-scan -- leak` and the commit scan | no findings |
| Plans | `spl_lint`, `plan_walk.py --no-hence --offline --strict development/epics/*/*.spl` | pass |

**Not run.** The single-write rate in every host; what a tool call carries and whether chat or message ids come with it, in every host; Claude Desktop in full (it needs the owner's account and its settings, so nothing was installed there; the README's "Claude Desktop, by hand" gives the steps); claude.ai and ChatGPT. Every claim below rests on the local run only until CI's `macos` job runs the tests.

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
checks = [{ command = "python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py' -v", by = "local" }]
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
