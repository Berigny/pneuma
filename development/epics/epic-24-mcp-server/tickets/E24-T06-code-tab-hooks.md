# E24-T06 · Code tab hook capture in the thin MCP spike

## Summary

**Role** engineer. **Target** `spikes/mcp-thin/`: a `hook` subcommand that writes Claude Code's hook calls into a spool beside the vault, and the server's drain of that spool into the vault, with its tests in CI's `macos` job, a section of the spike note at `docs/spikes/mcp-thin.md` and an entry in `docs/decisions.md`. **Depends on** [E24-T05](E24-T05-thin-mcp-spike.md).

## Tasks

1. Add `pneuma-mcp-thin hook --vault DIR`: read one Claude Code hook input on standard input and write it, by a temporary file and a rename, as one entry in `<vault>.spool` beside the vault (0700, each entry 0600). Never open the vault, write nothing on standard output and never exit 2. At a stop, read the transcript's last assistant message and its model at hook time.
2. Check the hook input's fields for `UserPromptSubmit`, `Stop` and `SessionEnd`, and the common fields, against Claude Code's hooks reference, and cite them in the spike note.
3. Drain the spool at the server's start and before each tool call, oldest first, into one capturer kept across calls with its memory, for client `claude-code` in the server's one scope. Remove an entry only once its events are in the vault. Move an entry that does not parse, or that capture refuses, to `rejected`, and report it. Write the project setting with capture on before the first hook capture.
4. Map `UserPromptSubmit` to a prompt, `Stop` to a stop with its own copy and, only beside it, the transcript's copy as the witness, and `SessionEnd` to the session's end. Take the client's prompt id as the turn id, or mint one per session in spool order. Set only the labels the client's data gives.
5. Add `--client claude-code`, so the Code tab's server recalls the hook turns in its client's read scope.
6. Test with scripted hook inputs and transcripts in throwaway folders, over stdio, in each protocol revision.
7. Write the spike note's section on hooks for the Code tab, with how to install them in one throwaway project and the departures, and record the owner's request and the readings in `docs/decisions.md`.

## Acceptance criteria

- [x] `pneuma-mcp-thin hook --vault DIR` writes one hook call as one whole entry in `<vault>.spool`, readable by its owner alone, without opening the vault, writes nothing on standard output and never exits 2.
- [x] A Code tab turn closed by the next prompt, and one closed by the session's end, come back from `recall` with codes as decimal strings and a grade above the lowest, in every revision rmcp 3.12.1 offers, and the spool is empty afterwards.
- [x] The transcript's copy is a witness only beside Stop's own copy, and a stop with no separate display source has no witness.
- [x] A spool entry that does not parse is moved aside to `rejected`, never fed, and reported with `spool-rejected`.
- [x] Turn ids are the client's prompt ids, or minted per session in spool order with no `turn-id` label, and a turn's labels are only those the client's data gives.
- [x] `verify` passes after the hooks have written, and the earlier tests pass in every revision.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml
cargo run --locked -p pneuma-scan -- leak
cargo run --locked -p pneuma-scan -- deletes
```

CI's `macos` job runs the tests and keeps them in `test-report-macos` as `pneuma-mcp-thin::stdio::<name>` and `pneuma-mcp-thin::lib::<module>::tests::<name>`.

## Notes

The owner asked on 2026-12-16 for the spike to capture the Code tab's turns through Claude Code's hooks, so they come back from `recall` ([decisions](../../../../docs/decisions.md#2026-12-16)). Epic 26's Claude Code plugin, [E26-T01](../../epic-26-capture-paths/tickets/E26-T01-claude-code-plugin.md), through the ingester and its spool ([E23-T02](../../epic-23-app-and-ingester/tickets/E23-T02-hook-spool.md)), replaces it.

Claude Code has no display hook, so the transcript, the client's own record of the chat, is the displayed copy, read only when it shows the turn's final message. Claude Code's hooks reference documents `prompt_id` on every event after the first prompt, so the spike takes it as the turn id. No hook input says whether a prompt was the person's, so `prompt-origin` is never set. Tool use, session lineage and capture gaps are left to [E26-T01](../../epic-26-capture-paths/tickets/E26-T01-claude-code-plugin.md), [E14-T06](../../epic-14-capture-and-verified-use/tickets/E14-T06-session-lineage.md) and [E14-T07](../../epic-14-capture-and-verified-use/tickets/E14-T07-capture-gaps.md). The spike note records every departure.

Installing the hooks changes a project's Claude Code settings, so the spike note documents it for one throwaway project and nothing is installed by the ticket.

## Result

Done on 2026-12-16. Added `pneuma-mcp-thin hook --vault DIR` and the spool beside the vault, which the server drains at start and before each tool call into one capturer kept across calls, after writing the project setting with capture on. The hook takes `UserPromptSubmit`, `Stop` and `SessionEnd`, as Claude Code's hooks reference gives them. At a stop it reads the transcript's last assistant message only when the transcript shows it ends the turn of the hook's prompt id, and that copy is the witness only beside Stop's own `last_assistant_message`. The client's `prompt_id` is the turn id. A turn's labels are `actor`, `client`, `turn-id` with a prompt id and `model` when the transcript names it; `prompt-origin` is never set. A first turn with a witness is Thin, score 40 when the next prompt closes it and 16 when the session's end does, and recall returns it; a stop with no witness stays at the lowest grade. `--client claude-code` sets the server's client, so recall reads the hook turns. Five new tests drive the hook and the server over stdio, beside E24-T05's nine, the first of them in all five revisions rmcp 3.12.1 offers, with six new unit tests of the spool's entries and events and of the transcript's reading, and `--client` in the command line's tests. The spike note's section is [Hooks for the Code tab](../../../../docs/spikes/mcp-thin.md#hooks-for-the-code-tab), with the install for one throwaway project and the departures, and `docs/decisions.md` holds the owner's request and the readings under 2026-12-16. No CI run has passed yet.

**Closed on 2026-12-16.** Pull request 24's CI and mutants runs passed. Merged to main as `11dcd11`, whose CI run 49644005742 passed 10 of 10 jobs; the record is pinned at that commit. The claims cite the `macos` job's `test-report-macos` for the spike's tests by name. The Epic 24 plan's task `code-tab-hooks` is complete. The spike is connected to no project yet: that waits for the owner, in one throwaway project as the spike note says.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:code-tab-hooks"
context = "epic-24"
goal = "A person's Claude Code tab turns are captured through its hooks into the thin MCP spike's vault, and come back from recall."
commit = "11dcd11b681cdd267098f0e9f6a57731e3816851"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "hook-writes-the-spool"
says = "pneuma-mcp-thin hook --vault DIR writes one hook call as one whole entry in <vault>.spool, readable by its owner alone, without opening the vault, writes nothing on stdout and never exits 2."
artifacts = [{ path = "docs/spikes/mcp-thin.md", section = "How it works", sha256 = "e8bebc4aa0a1f16188b951475676f4604c2a2a0429768fcce9e5937f6dd75017" }]
checks = [{ command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml", by = "local" }]
captured = [
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::stdio::the_hook_writes_nothing_on_stdout_and_never_exits_2", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::lib::spool::tests::entries_read_back_as_written", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
]

[[claim]]
id = "hook-turns-recalled"
says = "A Code tab turn closed by the next prompt, and one closed by the session's end, come back from recall with codes as decimal strings and a grade above the lowest, in every revision rmcp 3.12.1 offers, and the spool is empty afterwards."
artifacts = [{ path = "docs/spikes/mcp-thin.md", section = "How it works", sha256 = "e8bebc4aa0a1f16188b951475676f4604c2a2a0429768fcce9e5937f6dd75017" }]
checks = [{ command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml", by = "local" }]
captured = [
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::stdio::a_code_tab_turn_closed_by_the_next_prompt_comes_back_from_recall_in_each_revision", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::stdio::a_code_tab_turn_closed_by_the_session_end_while_the_server_runs_comes_back_from_recall", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
]

[[claim]]
id = "witness-from-a-second-source"
says = "The transcript's copy is a witness only beside Stop's own copy, and a stop with no separate display source has no witness."
artifacts = [{ path = "docs/spikes/mcp-thin.md", section = "How it works", sha256 = "e8bebc4aa0a1f16188b951475676f4604c2a2a0429768fcce9e5937f6dd75017" }]
checks = [{ command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml", by = "local" }]
captured = [
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::stdio::a_stop_with_no_separate_display_source_gets_no_witness", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::lib::spool::tests::a_witness_comes_only_from_a_second_source", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::lib::hook::tests::the_last_message_of_the_prompts_turn_is_read", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::lib::hook::tests::a_transcript_short_of_the_final_message_gives_nothing", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
]

[[claim]]
id = "malformed-entry-rejected"
says = "A spool entry that does not parse is moved aside to rejected, never fed, and reported with spool-rejected."
artifacts = [{ path = "docs/spikes/mcp-thin.md", section = "How it works", sha256 = "e8bebc4aa0a1f16188b951475676f4604c2a2a0429768fcce9e5937f6dd75017" }]
checks = [{ command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml", by = "local" }]
captured = [
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::stdio::a_malformed_spool_entry_is_moved_aside_and_reported", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
]

[[claim]]
id = "honest-turn-ids-and-labels"
says = "Turn ids are the client's prompt ids, or minted per session in spool order with no turn-id label, and a turn's labels are only those the client's data gives."
artifacts = [{ path = "docs/spikes/mcp-thin.md", section = "How it works", sha256 = "e8bebc4aa0a1f16188b951475676f4604c2a2a0429768fcce9e5937f6dd75017" }, { path = "docs/spikes/mcp-thin.md", section = "Departures", sha256 = "b1b4242fc8256728297d38ecbe65afaa3647430362fbd51e7fee6bfb9bc82996" }]
checks = [{ command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml", by = "local" }]
captured = [
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::lib::spool::tests::turn_ids_are_the_clients_or_minted_in_spool_order", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::stdio::a_code_tab_turn_closed_by_the_next_prompt_comes_back_from_recall_in_each_revision", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
]

[[claim]]
id = "verify-after-hooks"
says = "verify passes after the hooks have written, and the earlier tests pass in every revision."
artifacts = [{ path = "docs/spikes/mcp-thin.md", section = "What it serves", sha256 = "6cf222879811059369d07c1161704ab58e313f4f9636b4b994fd539de14c33e3" }]
checks = [{ command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml", by = "local" }]
captured = [
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::stdio::a_code_tab_turn_closed_by_the_next_prompt_comes_back_from_recall_in_each_revision", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::stdio::a_witnessed_turn_is_a_hit_with_its_codes_as_decimal_strings_in_each_revision", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::stdio::a_capture_is_written_at_once_and_read_back_in_each_revision", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::stdio::each_revision_lists_the_four_tools", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::stdio::refusals_are_tool_results_with_their_codes", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
  { run = "49644005742", job = "macos", test = "pneuma-mcp-thin::stdio::stdout_holds_only_protocol_messages_at_the_most_verbose_level", report = "0f5558622c1e25002ee8ed8dfd5339f02a34dc1d99c8af1b01178778348ed158" },
]
```
