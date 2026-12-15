# E24-T05 · Thin MCP spike over today's vault

## Summary

**Role** engineer. **Target** `spikes/mcp-thin/`, outside the workspace, with its tests in CI's `macos` job, its graph in the `deny` job, a spike note at `docs/spikes/mcp-thin.md` and entries in `docs/decisions.md`. **Depends on** [E07-T99](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) only, for the vault, capture, recall and verify crates as they stand; not on [E23-T99](../../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) or [E22-T99](../../epic-22-security-and-platform/tickets/E22-T99-finalise.md).

## Tasks

1. Set up `spikes/mcp-thin/` outside the workspace, with its own `Cargo.toml` and committed `Cargo.lock`, depending on the workspace crates by path: rmcp 3.12.1 with default features off and `server`, `macros` and `transport-io`, tokio 1.54.1 or later and schemars 1.2.3, with no `chrono` in its tree.
2. Open or make the vault folder named by `--vault`, with the SQLite log and a file key store. Refuse to run without one, and refuse a folder inside the repository.
3. Serve `capture_answer`, `recall`, `get` and `verify` over stdio with no login, each a library call. Give each result a `why`, `why_not` codes when refused, abstaining or not counted, and every code as a decimal string.
4. Return a refusal as a tool result, never a protocol error.
5. Log to standard error only.
6. Test over stdio, in each protocol revision rmcp 3.12.1 offers, with synthetic data in throwaway folders.
7. Add the tests to CI's `macos` job, and the spike's deny check and `chrono` check to the `deny` job.
8. Write the spike note, with how to connect the server to the Claude desktop app, and record the owner's decision and the readings in `docs/decisions.md`.

## Acceptance criteria

- [x] RULE-24-01. The server runs over stdio with no login. It opens or makes the vault folder named by `--vault`, refuses to run without one, refuses one inside the repository, and keeps its records across a restart.
- [x] RULE-24-04. `capture_answer` writes the text through the capturer and returns its id, its grade and `session-unknown`. `recall` and `get` return codes as decimal strings, and no result holds a JSON number, in every revision rmcp 3.12.1 offers from 2024-11-05 to 2026-07-28.
- [x] RULE-24-03. A refusal from each tool is a tool result with its `why_not` code.
- [x] RULE-24-02. At the most verbose log level, every line on stdout parses as a protocol message.
- [x] RULE-24-05. `verify` returns the thin verifier's report, and the vault passes it after every tool has written to it.
- [x] A second server on the same vault folder is refused while the first holds it.
- [x] The spike's graph passes `deny.toml` and holds no `chrono`, and its tests run in CI's `macos` job.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml
cargo +1.89.0 deny --manifest-path spikes/mcp-thin/Cargo.toml --locked --config deny.toml check
! cargo +1.89.0 tree --manifest-path spikes/mcp-thin/Cargo.toml --locked -i chrono
cargo run --locked -p pneuma-scan -- leak
```

CI's `macos` job runs the tests and keeps them in `test-report-macos` as `pneuma-mcp-thin::stdio::<name>`. The `deny` job runs the other two checks.

## Notes

The owner asked for this spike on 2026-12-15, to try pneuma from the Claude desktop app before Epic 24's server ([decisions](../../../../docs/decisions.md#2026-12-15)). It is a root task of this plan that waits only for the Epic 07 handoff, not for E23-T99 or E22-T99. The MCP server of [E24-T01](E24-T01-mcp-crate-setup.md) to [E24-T04](E24-T04-stdout-and-protocol-checks.md) replaces it, through the ingester.

The library and its features are [foundation 11](../../../../docs/foundation.md#11-deferred)'s MCP server row, and [E22-T01](../../epic-22-security-and-platform/tickets/E22-T01-mcp-library-check.md) probed them. The capture card, `/capture-mode`, `place`, `flag_turn` and the `record_*` tools are left to Epic 24 and Epic 26, as the spike note lists.

The server writes the vault directly, which departs from the design, where the app's ingester is the only writer. The keychain is E22-T03's; the spike uses a file key store. The note records every departure.

## Result

Done on 2026-12-16. Built `spikes/mcp-thin/`, the crate `pneuma-mcp-thin` in its own workspace with its own lock file. It holds the vault on one thread, folds and indexes its log as the synth runner does, and serves `capture_answer`, `recall`, `get` and `verify` over stdio with rmcp 3.12.1. `rmcp-macros` is held at 3.12.1 in the lock file, since 3.14.0 calls what rmcp 3.12.1 lacks. A `capture_answer` record keeps the lowest grade, since no witness and no setting reach the server, so recall skips it and says why; `get` reads it back by id. The tests make a witnessed turn through the library, as a hook path would, to show a recall hit with its codes as decimal strings. Nine tests drive the binary over stdio in all five revisions rmcp 3.12.1 offers, with seven unit tests of the command line, the log's levels, the hit check's codes and paths. The second server is refused by the log's lease. The tests run in CI's `macos` job and the spike's graph in the `deny` job. The spike note is `docs/spikes/mcp-thin.md`, with the departures, and `docs/decisions.md` holds the owner's decision and the readings under 2026-12-15. No CI run has passed yet.

**Closed on 2026-12-16.** Pull request 21's CI and mutants runs passed, its macOS job on the pull request's run after the push run's found no runner. Merged to main as `159469e`, whose CI run 49576978049 passed 10 of 10 jobs; the record is pinned at that commit. The claims cite the `macos` job's `test-report-macos` for the spike's 16 tests by name, and the `deny` and `macos` jobs whole for the spike's graph and its place in CI. The Epic 24 plan takes the Epic 07 handoff here, and its task `thin-mcp-spike` is complete. The spike is not yet connected to a client: that changes the owner's app settings, and waits for the owner.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:thin-mcp-spike"
context = "epic-24"
goal = "The owner can try pneuma from the Claude desktop app: a thin MCP server over today's vault serves capture, recall, get and verify over stdio, with codes as decimal strings and refusals as tool results."
commit = "159469e27769dee2eba3df378c19b1f829febb1a"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-24-01-stdio-vault"
says = "The server runs over stdio with no login, opens or makes the vault folder named by --vault, refuses none or one inside the repository, and keeps its records across a restart."
artifacts = [{ path = "docs/spikes/mcp-thin.md", section = "Build and run", sha256 = "5b3f3247af2fa71b504ea1023453e52aca2d30f70f1b0671dea72ebe7e6fabf4" }]
checks = [{ command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml", by = "local" }]
captured = [
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::stdio::the_command_line_and_the_folders_are_checked_before_anything_is_written", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::stdio::a_reopened_vault_keeps_the_record", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::lib::args::tests::a_vault_is_required_and_the_keys_default_beside_it", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::lib::held::tests::a_path_resolves_through_its_nearest_existing_folder", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
]

[[claim]]
id = "rule-24-04-codes-as-strings"
says = "capture_answer writes through the capturer with session-unknown, and recall and get return codes as decimal strings with no JSON number, in every revision rmcp 3.12.1 offers."
artifacts = [{ path = "docs/spikes/mcp-thin.md", section = "What it serves", sha256 = "cbfd92e28d786530dce56fe91e2a5ecaad0702566faf114409a2930f903ce4ee" }]
checks = [{ command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml", by = "local" }]
captured = [
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::stdio::a_capture_is_written_at_once_and_read_back_in_each_revision", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::stdio::a_witnessed_turn_is_a_hit_with_its_codes_as_decimal_strings_in_each_revision", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::stdio::each_revision_lists_the_four_tools", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
]

[[claim]]
id = "rule-24-03-refusals"
says = "A refusal from each tool is a tool result with its why_not code."
artifacts = [{ path = "docs/spikes/mcp-thin.md", section = "What it serves", sha256 = "cbfd92e28d786530dce56fe91e2a5ecaad0702566faf114409a2930f903ce4ee" }]
checks = [{ command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml", by = "local" }]
captured = [
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::stdio::refusals_are_tool_results_with_their_codes", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::lib::held::tests::each_hit_check_has_its_code", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
]

[[claim]]
id = "rule-24-02-stdout-canary"
says = "At the most verbose log level every stdout line parses as a protocol message."
artifacts = [{ path = "docs/spikes/mcp-thin.md", section = "Build and run", sha256 = "5b3f3247af2fa71b504ea1023453e52aca2d30f70f1b0671dea72ebe7e6fabf4" }]
checks = [{ command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml", by = "local" }]
captured = [
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::stdio::stdout_holds_only_protocol_messages_at_the_most_verbose_level", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::stdio::the_canary_refuses_what_is_not_a_protocol_message", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::lib::log::tests::levels_above_the_most_verbose_are_off", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
]

[[claim]]
id = "rule-24-05-verify"
says = "verify returns the thin verifier's report, and the vault passes it after every tool has written to it."
artifacts = [{ path = "docs/spikes/mcp-thin.md", section = "What it serves", sha256 = "cbfd92e28d786530dce56fe91e2a5ecaad0702566faf114409a2930f903ce4ee" }]
checks = [{ command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml", by = "local" }]
captured = [
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::stdio::a_capture_is_written_at_once_and_read_back_in_each_revision", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::stdio::a_witnessed_turn_is_a_hit_with_its_codes_as_decimal_strings_in_each_revision", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::stdio::refusals_are_tool_results_with_their_codes", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::stdio::a_reopened_vault_keeps_the_record", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
]

[[claim]]
id = "one-server-per-vault"
says = "A second server on the same vault folder is refused while the first holds it."
artifacts = [{ path = "docs/spikes/mcp-thin.md", section = "Departures from the design", sha256 = "6584959f97c42d82927787bd0b9a53d20a6b6635a9ed60b03470448200b0a8fc" }]
checks = [{ command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml", by = "local" }]
captured = [
  { run = "49576978049", job = "macos", test = "pneuma-mcp-thin::stdio::a_second_server_on_the_same_folder_is_refused", report = "23695ba0709bd3ce47425a63ee97ecab1aa0a8394fb1f846c4d78c0bca41dc90" },
]

[[claim]]
id = "spike-in-ci"
says = "The spike's graph passes deny.toml with no chrono, and its tests run in CI's macos job."
artifacts = [{ path = "docs/contracts/ci.md", section = "Readings", sha256 = "f7f3e9a49c0a2366db4701481adb9e38c82579b3fd61a9c67bce3e76a872f42a" }]
checks = [{ command = "cargo +1.89.0 deny --manifest-path spikes/mcp-thin/Cargo.toml --locked --config deny.toml check", by = "local" }]
captured = [
  { run = "49576978049", job = "deny" },
  { run = "49576978049", job = "macos" },
]
```
