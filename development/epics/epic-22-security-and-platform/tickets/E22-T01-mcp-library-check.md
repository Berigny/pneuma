# E22-T01 · Check the Rust MCP library and protocol revisions

## Summary

**Role** engineer. **Target** `spikes/mcp-probe/`, a probe server outside the workspace, with its own lock file and tests that drive it over stdio. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md); inside this plan it is a root task (`no-deps-mcp-library-check`).

## Tasks

1. Write a probe server with `rmcp` 3.12.1 (`default-features = false`, with server, macros and transport-io), `tokio` 1.54.1 or later and `schemars` 1.2.3.
2. Run CI's msrv and deny commands against the probe's manifest with the repository's `deny.toml`, and check that `chrono` is not in its tree.
3. Add a tool that returns the 194-bit code from `spikes/vectors/round-trip.json`, and a tool that always refuses.
4. Write tests that drive the probe over stdio in each protocol revision from 2024-11-05 to 2026-07-28 that the library offers, at the most verbose log level.
5. Check that stdout holds only protocol messages, that the refusal comes back as a tool result, and that the code arrives as a decimal string equal to the vector's.

## Acceptance criteria

- [x] RULE-22-01 and RULE-22-02. The probe passes in every revision.
- [x] RULE-22-01. The msrv and deny commands pass on the probe, and `chrono` is not in its tree.
- [x] RULE-22-02. Stdout holds only protocol messages at the most verbose log level.
- [x] RULE-22-02. In each revision the refusal is a tool result and the code is a decimal string.

## Verification

On the owner's Mac, from the repository root:

```sh
M=spikes/mcp-probe/Cargo.toml
cargo +1.89.0 check --manifest-path "$M" --all-targets --locked
cargo +1.89.0 deny --manifest-path "$M" --locked check --config deny.toml
! cargo tree --manifest-path "$M" --locked -i chrono
cargo test --manifest-path "$M" --locked
```

Record the revisions the tests covered, by date, and the library's version. A revision in the range that the library does not offer is recorded as not run, with the reason. Then `HENCE_AGENT=engineer hence task complete mcp-library-check development/epics/epic-22-security-and-platform/epic-22-security-and-platform.spl --agent engineer`.

## Notes

The MCP server row of [foundation 11](../../../../docs/foundation.md#11-deferred) sets the library, its features and the three checks. "Codes and walks" in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes) asks the 194-bit code to round-trip as a decimal string through MCP.

The vector is described in [the codes-and-walks spike](../../../../docs/spikes/codes-and-walks.md). [auth.md, section 2](../../../../docs/auth.md#2-the-first-build-no-account): the server runs over stdio with no login.

The probe stays outside the workspace, as `spikes/similarity/` does for F6.4. Its folder name is this plan's choice. The server that ships is [E24-T01](../../epic-24-mcp-server/tickets/E24-T01-mcp-crate-setup.md)'s.

## Result

Run on 2026-12-16 on the owner's Mac, macOS 26.5.2 (x86_64), from `main` at `e2b0f95` with this change on top. No CI run has passed yet.

Built `spikes/mcp-probe/`, the crate `pneuma-mcp-probe` in its own workspace with its own lock file and `.gitignore`. It serves two tools over stdio: `round_trip_code` returns the vector's record and tagged code, read into the binary from `spikes/vectors/round-trip.json` and checked to be a canonical decimal string of 59 digits; `refuse` takes `{ask}` and always answers with `isError` set and `why_not` `["probe-always-refuses"]`. Its log writes every event of the probe and of the library to standard error, at the level `--log` names.

**Versions.** rmcp 3.12.1, rmcp-macros 3.12.1, tokio 1.54.2, schemars 1.2.3, serde 1.0.230, serde_json 1.0.157, tracing 0.1.45. Local builds on rustc 1.100.1, the msrv check on 1.89.0, cargo-deny 0.22.3. Every version the ticket pins exists and resolves. One hold: rmcp 3.12.1's requirement allows rmcp-macros 3.15.0, which calls `reject_cursor`, a function rmcp 3.12.1 does not have, so the build fails; the lock file holds rmcp-macros at 3.12.1, as the thin MCP spike's does.

**Revisions.** rmcp 3.12.1 offers 2024-11-05, 2025-03-26, 2025-06-18, 2025-11-25 and 2026-07-28 (`ProtocolVersion::KNOWN_VERSIONS`): every revision in the range, so none is recorded as not run. A test checks that list against the library's own and against `supportedVersions` from `server/discover`. Up to 2025-11-25 the tests open with `initialize`, which answers with the same revision; 2026-07-28 has no handshake, and each request carries the revision in `_meta`.

| Check | Command or test | Outcome |
|---|---|---|
| msrv | `cargo +1.89.0 check --manifest-path spikes/mcp-probe/Cargo.toml --all-targets --locked` | pass |
| deny | `cargo +1.89.0 deny --manifest-path spikes/mcp-probe/Cargo.toml --locked --config deny.toml check` | pass: advisories, bans, licences and sources ok |
| no chrono | `cargo tree --manifest-path spikes/mcp-probe/Cargo.toml --locked -i chrono` fails: no package matches | pass |
| Every revision | `the_probe_passes_in_every_revision_at_the_most_verbose_level`, in all five | pass |
| Stdout | Every stdout line at `--log trace` is one JSON-RPC 2.0 message, in all five; standard error holds the library's and the probe's trace events | pass |
| Refusal | `refuse` answers with a result with `isError`, never a protocol error, in all five (`a_refusal_is_a_tool_result_in_every_revision`) | pass |
| Code | The coordinate is a string equal to the vector's `code`, in the text content and in the structured content, with no JSON number in the value and the digits never bare on stdout, in all five | pass |
| Tests | `cargo test --manifest-path spikes/mcp-probe/Cargo.toml --locked`, debug and release: 6 unit tests and 7 over stdio | pass |
| Lint | the probe's `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` | pass |

**Readings.**

- The deny command as this ticket's Verification writes it, with `--config deny.toml` after `check`, is refused by cargo-deny 0.22.3 as a usage error. The option goes before `check`, as CI's `deny` job runs it for the thin MCP spike ([CI contract](../../../../docs/contracts/ci.md), reading 50). The table records that form.
- rmcp 3.12.1 sends `structuredContent` in every revision, 2024-11-05 and 2025-03-26 included, which do not define it. The text content carries the same value, and the tests compare the two.
- In 2026-07-28, rmcp 3.12.1 answers `server/discover` before its session starts, and the session starts with the first other request. A client that discovers and then closes the channel ends `serve()` with "connection closed: initialize request", so the probe exits 1. Stdout still holds only the protocol. A test keeps this reading, so a new release shows a change.

In CI, the `macos` job runs the probe's tests through the test report's prefix, the `deny` job checks its graph under `deny.toml` with `chrono` refused last, and the `msrv` job checks it on 1.89.0 ([CI contract](../../../../docs/contracts/ci.md), reading 52). The rmcp-macros hold is recorded in [decisions](../../../../docs/decisions.md), 2026-12-16. At close, the claims cite those jobs and the tests by id in `test-report-macos`.

## Closed

**Closed on 2026-12-16.** Pull request 35's CI and mutants runs passed 29 of 29 checks, after a merge of main that put the render probe's `macos` step and reading 51 before this ticket's step and reading 52. Merged to main as `837ca70`, whose CI run 49769989205 passed 10 of 10 jobs; the record is pinned at that commit. The revision, stdout and refusal claims cite the probe's tests by name in the `macos` job's `test-report-macos`; the msrv and deny claim cites the `msrv` and `deny` jobs whole, which run the probe's steps (CI contract reading 52). The plan's task `mcp-library-check` is complete.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:mcp-library-check"
context = "epic-22"
goal = "rmcp 3.12.1 without default features passes the msrv and deny commands, and a probe server keeps stdout for the protocol, returns refusals as tool results and carries the 194-bit code as a decimal string in every protocol revision from 2024-11-05 to 2026-07-28 that the library offers."
commit = "837ca702525339add3d4918f3f81f346ed2730b0"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-22-01-02-every-revision"
says = "The probe passes in every revision from 2024-11-05 to 2026-07-28 that rmcp 3.12.1 offers, and it offers all five."
artifacts = [{ path = "spikes/mcp-probe/tests/stdio.rs", sha256 = "c07d7cbf865e3e4e5d1b13961619951f555e72f7a1ebb3e2a62adaaac949b043" },
             { path = "development/epics/epic-22-security-and-platform/tickets/E22-T01-mcp-library-check.md", section = "Result", sha256 = "4dd57c1f94a59ab71736b020fe4513ddd76f8faf9182b503a9dcf483ebeba054" }]
checks = [{ command = "cargo test --manifest-path spikes/mcp-probe/Cargo.toml --locked", by = "local" }]
captured = [
  { run = "49769989205", job = "macos", test = "pneuma-mcp-probe::stdio::the_probe_passes_in_every_revision_at_the_most_verbose_level", report = "f39b8217ecefd85327d36eb203a297c9e2780d66f62eb3c8af5ec927b5864c3f" },
  { run = "49769989205", job = "macos", test = "pneuma-mcp-probe::stdio::the_library_offers_each_revision_in_the_range", report = "f39b8217ecefd85327d36eb203a297c9e2780d66f62eb3c8af5ec927b5864c3f" },
]

[[claim]]
id = "rule-22-01-msrv-deny"
says = "The msrv and deny commands pass on the probe with the repository's deny.toml, and chrono is not in its tree."
artifacts = [{ path = "spikes/mcp-probe/Cargo.toml", sha256 = "f75dab083e89f82c21e8a75fe496f0d4c9be2312cfeacd0acbe38316af36e08c" },
             { path = "spikes/mcp-probe/Cargo.lock", sha256 = "dd4dd45116bcdde0939506f63ad3fbccb6b7f8f955ab4312dc77370650d04597" }]
checks = [{ command = "cargo +1.89.0 check --manifest-path spikes/mcp-probe/Cargo.toml --all-targets --locked", by = "local" },
          { command = "cargo +1.89.0 deny --manifest-path spikes/mcp-probe/Cargo.toml --locked --config deny.toml check", by = "local" },
          { command = "cargo tree --manifest-path spikes/mcp-probe/Cargo.toml --locked -i chrono", by = "local" }]
captured = [
  { run = "49769989205", job = "msrv" },
  { run = "49769989205", job = "deny" },
]

[[claim]]
id = "rule-22-02-stdout"
says = "At the most verbose log level every stdout line is a protocol message, in every revision."
artifacts = [{ path = "spikes/mcp-probe/src/log.rs", sha256 = "6a9b989a8182006154b863ef31157542c22b6ccd7ceb32db02f870f518c9e3b9" },
             { path = "spikes/mcp-probe/tests/stdio.rs", sha256 = "c07d7cbf865e3e4e5d1b13961619951f555e72f7a1ebb3e2a62adaaac949b043" }]
checks = [{ command = "cargo test --manifest-path spikes/mcp-probe/Cargo.toml --locked", by = "local" }]
captured = [
  { run = "49769989205", job = "macos", test = "pneuma-mcp-probe::stdio::the_probe_passes_in_every_revision_at_the_most_verbose_level", report = "f39b8217ecefd85327d36eb203a297c9e2780d66f62eb3c8af5ec927b5864c3f" },
  { run = "49769989205", job = "macos", test = "pneuma-mcp-probe::stdio::the_canary_refuses_what_is_not_a_protocol_message", report = "f39b8217ecefd85327d36eb203a297c9e2780d66f62eb3c8af5ec927b5864c3f" },
  { run = "49769989205", job = "macos", test = "pneuma-mcp-probe::stdio::a_usage_error_writes_nothing_on_stdout", report = "f39b8217ecefd85327d36eb203a297c9e2780d66f62eb3c8af5ec927b5864c3f" },
  { run = "49769989205", job = "macos", test = "pneuma-mcp-probe::lib::log::tests::levels_above_the_most_verbose_are_off", report = "f39b8217ecefd85327d36eb203a297c9e2780d66f62eb3c8af5ec927b5864c3f" },
]

[[claim]]
id = "rule-22-02-refusal-and-code"
says = "In each revision the refusal is a tool result and the code is a decimal string equal to the vector's."
artifacts = [{ path = "spikes/mcp-probe/src/server.rs", sha256 = "0d5ead4b4239d2ed9630a0f2cf41036fe2f010100162ced1cfab0cc821467c60" },
             { path = "spikes/mcp-probe/src/vector.rs", sha256 = "96f2c654bbb3cd0c67c992b3bcc80eb0c47df4d07a66b9694f5f2013ef5dcf0f" },
             { path = "spikes/mcp-probe/tests/stdio.rs", sha256 = "c07d7cbf865e3e4e5d1b13961619951f555e72f7a1ebb3e2a62adaaac949b043" }]
checks = [{ command = "cargo test --manifest-path spikes/mcp-probe/Cargo.toml --locked", by = "local" }]
captured = [
  { run = "49769989205", job = "macos", test = "pneuma-mcp-probe::stdio::a_refusal_is_a_tool_result_in_every_revision", report = "f39b8217ecefd85327d36eb203a297c9e2780d66f62eb3c8af5ec927b5864c3f" },
  { run = "49769989205", job = "macos", test = "pneuma-mcp-probe::stdio::the_code_as_a_json_number_is_caught", report = "f39b8217ecefd85327d36eb203a297c9e2780d66f62eb3c8af5ec927b5864c3f" },
  { run = "49769989205", job = "macos", test = "pneuma-mcp-probe::lib::server::tests::a_refusal_is_an_error_result_with_its_code", report = "f39b8217ecefd85327d36eb203a297c9e2780d66f62eb3c8af5ec927b5864c3f" },
  { run = "49769989205", job = "macos", test = "pneuma-mcp-probe::lib::server::tests::the_code_tool_answers_with_the_vectors_tagged_code", report = "f39b8217ecefd85327d36eb203a297c9e2780d66f62eb3c8af5ec927b5864c3f" },
  { run = "49769989205", job = "macos", test = "pneuma-mcp-probe::lib::vector::tests::the_built_in_vector_has_its_code", report = "f39b8217ecefd85327d36eb203a297c9e2780d66f62eb3c8af5ec927b5864c3f" },
]
```
