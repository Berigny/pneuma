# E14-T03 · F8.1c Taint sources: ToolUsed, taint_sources and taint events

## Summary

**Role** engineer. **Target** `ToolUse`, the `ToolUsed` event, a model's taint flag, the person's clearing and `taint` events in `pneuma-capture`, with the taint-source vectors and a new version of the evidence set. **Depends on** [E14-T01](E14-T01-turn-close.md).

## Tasks

1. Add `ToolUse { session, turn, kind: ToolKind }` and the `ToolUsed` event, which reports a tool call by kind and never its content.
2. Map each client's hook tool names to the six kinds of the evidence set's `tool` enum, and refuse a tool of no kind.
3. Write a `taint` event for the session from the seq of a `ToolUsed` whose kind is in `taint_sources`. Every reply closed after it is tainted to the session's end, and replies closed before it are not.
4. Write the taint-source vectors: a read before a reply taints it, the same read after the reply taints the next, a kind not in the list taints nothing, and a changed list is a new rule version.
5. Record the tool-name mapping.
6. Read a model's `flag_turn` on a turn of its own session as a taint source: write a `taint` event from the flagged turn's seq, as a tool read would. Refuse a flag on another session's turn with `why_not: not-own-session`. A flag never clears taint or lowers a grade.
7. Read the person's `taint-cleared` act as an overturn condition on that turn's taint, in a new version of the evidence set ([decide contract](../../../../docs/contracts/decide.md)). Clearing one turn leaves the taint it passed on, and no model act clears taint.
8. Add flag and clearing cases to the taint-source and V vectors: a flag taints its session from the flagged turn on; a flag on another session is refused; clearing lifts the turn's taint at the next recount and leaves taint it passed on; a model's attempt to clear writes nothing.

## Acceptance criteria

- [x] RULE-14-05. The taint-source vectors pass.
- [x] RULE-14-05. A changed `taint_sources` list changes the evidence set's hash, so it is a new rule version.
- [x] RULE-14-05. A kind not in the list writes no taint event, and taint lasts to the session's end.
- [x] RULE-14-01. Zero unexplained mutants, CI is green, the capture generator's `--check` passes, and the tool-name mapping is recorded in `docs/decisions.md`.
- [x] RULE-14-05. A model's flag taints only its own session from the flagged turn, and never clears taint or lowers a grade.
- [x] RULE-14-05. The person's clearing lifts that turn's taint at the next recount, as a new version of the evidence set whose hash changes, and no model act clears taint.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_capture_vectors.py --check
python3 -B tools/make_decide_vectors.py --check
cargo test --locked -p pneuma-capture
cargo mutants -p pneuma-capture
```

Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete taint-sources development/epics/epic-14-capture-and-verified-use/epic-14-capture-and-verified-use.spl --agent engineer`.

## Notes

Step F8.1c in [foundation-steps.json](../../../../docs/foundation-steps.json). "Taint sources" in [foundation 3.3, `pneuma-capture`](../../../../docs/foundation.md#pneuma-capture-f4-thin-f8) and in [5.9](../../../../docs/foundation.md#59-pneuma-capture), and taint in [design 7](../../../../docs/design.md#7-recall).

[decide.md](../../../../docs/contracts/decide.md#readings), reading 19, ships `web-fetch`, `web-search` and `outside-tool` as the first slice's taint sources. `shell`, `file-read` and `file-edit` stay out. Its [open questions](../../../../docs/contracts/decide.md#open-questions) leave the hook-name mapping to F8.1c ([finding 03](../findings/03-handed-on-questions.md)).

Per-client taint signals wait for real clients ([foundation 11](../../../../docs/foundation.md#11-deferred)). Client tests may add a kind by a new version of the set, which a changed hash names.

Clearing taint was not in the foundation ([question 17](../../../../docs/foundation.md#12-open-questions-for-the-owner)). It was answered on 2026-12-12 ([decisions](../../../../docs/decisions.md)): a model may flag its own session's turns, and only the person clears taint (design 6, "Write tools", and design 7, "Taint"). The flag tool is served by [E24-T03](../../epic-24-mcp-server/tickets/E24-T03-write-tools.md).

## Result

Done on 2026-12-16. Built the taint sources in `crates/pneuma-capture`, from the Python reference `tools/ref/capture.py` first. `ToolUse` carries a `ToolKind`, one of the evidence set's six tool kinds, and `ToolKind::of_hook` maps each client's hook tool names to them, an MCP server's tool to `outside-tool` but pneuma's own, and refuses any other name with `unknown-tool`; the mapping is section 9.4 of `docs/contracts/capture.md` and is recorded in `docs/decisions.md` ("Readings of taint sources", 2026-12-16). A `ToolUsed` of a kind in `taint_sources` keeps the tool with its turn and writes the session's `taint` event at once, after any turn its arrival closed, so every reply closed after it is tainted to the session's end and none before; a second delivery is held by a keyed hash. `HookEvent::TurnFlagged` writes a `taint` event of source `flag` naming a turn of the flagging session's own, refused with `not-own-session` otherwise and `record` for a record the fold does not grade; it writes no grade and clears nothing. The person's clearing is an act of the new kind `taint-cleared`, which needs a person and names one turn. The evidence set has a new version under its id: taint is the conclusion `tainted` of the default rule `taint-of-session`, which the overturn condition `cleared` overturns on the person's clearing, so a cleared turn is untainted at the next recount and the turns after it keep theirs; its hash is now `sha256:51dc6e74f129b195088afdeeda8315c058b78b7b677586b1c252e19fd33f765f`, and a changed `taint_sources` list changes it and is refused at load. The fold lists a flag's `from` and the batch's clearings, and a record's `tainted` honours both (`docs/contracts/state.md`, reading 55). The profile's `taint` source adds `flag` and `act` adds `taint-cleared` (`docs/contracts/profile.md`, reading 36). `later-step` is gone. `CaptureRule::ALL` adds `taint-read`, `flag` and `clear`, each of whose removal changes W31, W33 and W34. `spikes/vectors/capture/turns.json` gains W31-W35, R8-R10 and K1-K5, R4 and R5 changed, and each turn's `tainted`; `spikes/vectors/decide/evidence.json` gains V3-flag, V3-cleared and their variants and six V11 cases. The contracts `docs/contracts/capture.md` (section 9, readings 44 to 47), `docs/contracts/decide.md` (readings 88 and 89, reading 17 superseded in part), `docs/contracts/state.md` (reading 55) and `docs/contracts/profile.md` (reading 36) record the readings. The tests by criterion: the taint-source vectors, `vectors::scripted_sessions_on_mem_log` and `..._on_sqlite_log` (W31-W35), `vectors::refusals_change_nothing` (R4, R5, R8-R10) and `vectors::hook_tool_names` (K1-K5); a changed list, `capture::a_changed_taint_list_is_a_new_rule_version` and decide V12; a kind not in the list and taint to the session's end, W31, W32 and `capture::a_taint_source_s_tool_writes_its_taint_at_once`; a flag, W33, R5 and `capture::a_flag_names_a_turn_of_its_own_session`; clearing, W34, R9, R10, `capture::a_clearing_is_the_person_s_act_alone` and V3-cleared, V3-cleared-flag, V3-cleared-one-turn and V3-cleared-passed-on through `pneuma-rules`' `decide.rs` and `pneuma-decide`'s vectors. `cargo mutants --in-diff` over the change to the crates' sources tested 116 mutants: 81 caught, 22 unviable and 13 missed, each a test gap, closed and none excluded: `capture::a_second_read_returns_the_close_it_settles` and a second and a third read in `capture::a_taint_source_s_tool_writes_its_taint_at_once`, a D28 near miss of a flag from its own seq, and the state sessions H54-flagged-turn and H55-cleared-turn; a second run over the thirteen's functions tested 43, 41 caught and 2 unviable, none missed (`docs/contracts/capture.md`, Mutants). No CI run has passed yet.

**Closed on 2026-12-16.** Pull request 27's CI and mutants runs passed. Merged to main as `ca185c3`, whose CI run 49676717596 passed 10 of 10 jobs; the record is pinned at that commit. The claims cite the `rust` job's `test-report-rust` for the capture and rule-set tests by name, and the `vectors`, `rust`, `scan`, `macos` and `no-network` jobs whole. The plan's task `taint-sources` is complete.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:taint-sources"
context = "epic-14"
goal = "Taint comes from listed tool reads and a model's flag on its own session, and only the person clears it."
commit = "ca185c398030c9a45e4f7d56bfdce940d570e303"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-14-05"
says = "The taint-source vectors pass."
artifacts = [{ path = "docs/contracts/capture.md", section = "9.1 A tool of a taint source", sha256 = "5aace5a71529ebc0db013d36dd6ccf703a75cfca247f0a626052498d6822957f" }, { path = "spikes/vectors/capture/turns.json", sha256 = "a6dbba50c34ac18c61258d3d9fb15521bc75a2404dc43d6dee4ada95b2fecb20" }, { path = "crates/pneuma-capture/tests/vectors.rs", sha256 = "1f91efbdfd75ff87436c6dfa9687e9916e6d353f062f7637e647f7a7ffa23d8a" }]
checks = [{ command = "python3 -B tools/make_capture_vectors.py --check", by = "local" }, { command = "cargo test --locked -p pneuma-capture --test vectors", by = "local" }]
captured = [
  { run = "49676717596", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_mem_log", report = "5e597823595189ecb2cbdaba7e45474a7c5be8ee348ef09178a7f5b8f1b91f5c" },
  { run = "49676717596", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_sqlite_log", report = "5e597823595189ecb2cbdaba7e45474a7c5be8ee348ef09178a7f5b8f1b91f5c" },
  { run = "49676717596", job = "rust", test = "pneuma-capture::vectors::refusals_change_nothing", report = "5e597823595189ecb2cbdaba7e45474a7c5be8ee348ef09178a7f5b8f1b91f5c" },
  { run = "49676717596", job = "rust", test = "pneuma-capture::vectors::hook_tool_names", report = "5e597823595189ecb2cbdaba7e45474a7c5be8ee348ef09178a7f5b8f1b91f5c" },
  { run = "49676717596", job = "rust", test = "pneuma-capture::vectors::leaving_out_any_capture_rule_fails_a_vector", report = "5e597823595189ecb2cbdaba7e45474a7c5be8ee348ef09178a7f5b8f1b91f5c" },
  { run = "49676717596", job = "vectors" },
]

[[claim]]
id = "rule-14-05-hash"
says = "A changed taint_sources list changes the evidence set's hash, so it is a new rule version."
artifacts = [{ path = "crates/pneuma-capture/tests/capture.rs", sha256 = "be97b6d77ed34885fe895ab0a80ec9bf630031242e8d2a6d0ba8f0ee95ee585a" }, { path = "spikes/vectors/decide/evidence.json", sha256 = "68803a1d0957b7d78e37e69a7fcc3c19f6f72a3f11e4a56b7f546515efd15ee5" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture a_changed_taint_list_is_a_new_rule_version", by = "local" }, { command = "python3 -B tools/make_decide_vectors.py --check", by = "local" }]
captured = [
  { run = "49676717596", job = "rust", test = "pneuma-capture::capture::a_changed_taint_list_is_a_new_rule_version", report = "5e597823595189ecb2cbdaba7e45474a7c5be8ee348ef09178a7f5b8f1b91f5c" },
  { run = "49676717596", job = "rust", test = "pneuma-rules::decide::a_changed_taint_sources_list_changes_the_sets_hash", report = "5e597823595189ecb2cbdaba7e45474a7c5be8ee348ef09178a7f5b8f1b91f5c" },
  { run = "49676717596", job = "vectors" },
]

[[claim]]
id = "rule-14-05-kinds"
says = "A kind not in the list writes no taint event, and taint lasts to the session's end."
artifacts = [{ path = "docs/contracts/capture.md", section = "9.4 Hook tool names", sha256 = "9553a620b6eed22d838ca445456b0f21be37cc7dfd67f1c6d88583e58800722c" }, { path = "crates/pneuma-capture/src/capturer/taint.rs", sha256 = "f40f6804f46af7730e290fc9083be4e01840c4316f0343fbcbd323c301676ce8" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture a_taint_source_s_tool_writes_its_taint_at_once", by = "local" }]
captured = [
  { run = "49676717596", job = "rust", test = "pneuma-capture::capture::a_taint_source_s_tool_writes_its_taint_at_once", report = "5e597823595189ecb2cbdaba7e45474a7c5be8ee348ef09178a7f5b8f1b91f5c" },
  { run = "49676717596", job = "rust", test = "pneuma-capture::capture::a_second_read_returns_the_close_it_settles", report = "5e597823595189ecb2cbdaba7e45474a7c5be8ee348ef09178a7f5b8f1b91f5c" },
  { run = "49676717596", job = "rust", test = "pneuma-capture::capture::the_tool_kinds_are_the_evidence_set_s_enum", report = "5e597823595189ecb2cbdaba7e45474a7c5be8ee348ef09178a7f5b8f1b91f5c" },
  { run = "49676717596", job = "rust", test = "pneuma-rules::decide::taint_events_are_the_tool_uses_of_the_listed_kinds", report = "5e597823595189ecb2cbdaba7e45474a7c5be8ee348ef09178a7f5b8f1b91f5c" },
]

[[claim]]
id = "rule-14-01-mutants"
says = "Zero unexplained mutants, CI is green, the capture generator's --check passes, and the tool-name mapping is recorded."
artifacts = [{ path = "docs/contracts/capture.md", section = "Mutants", sha256 = "0058d10108ba79aeda828af9f6bc081ba36464d486d7fc418e73b09a58b04e0f" }, { path = "docs/decisions.md", section = "Readings of taint sources", sha256 = "9169793b7839352ec853d4875bfc76e2d8648089f421de7741451049109b311b" }, { path = "tools/hand_mutants.toml", sha256 = "ac20e948d39fbf63ed0c262f2c09149ff2082879418ec449d6ff6080b5729ef0" }]
checks = [{ command = "cargo mutants --in-diff", by = "local" }]
captured = [
  { run = "49676717596", job = "rust" },
  { run = "49676717596", job = "vectors" },
  { run = "49676717596", job = "scan" },
  { run = "49676717596", job = "macos" },
  { run = "49676717596", job = "no-network" },
]

[[claim]]
id = "rule-14-05-flag"
says = "A model's flag taints only its own session from the flagged turn, and never clears taint or lowers a grade."
artifacts = [{ path = "docs/design.md", section = "Write tools", sha256 = "7af626af87a69d1276899ae2fc8b48dee7fb62a34b3e77cef087958535f56ae0" }, { path = "docs/contracts/capture.md", section = "9.2 A model's flag", sha256 = "2d8e00ccf82cd577ec10a768ae521adfd72cae318a56f1749a227bfc37d10890" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture a_flag_names_a_turn_of_its_own_session", by = "local" }]
captured = [
  { run = "49676717596", job = "rust", test = "pneuma-capture::capture::a_flag_names_a_turn_of_its_own_session", report = "5e597823595189ecb2cbdaba7e45474a7c5be8ee348ef09178a7f5b8f1b91f5c" },
  { run = "49676717596", job = "vectors" },
]

[[claim]]
id = "rule-14-05-clear"
says = "The person's clearing lifts that turn's taint at the next recount, as a new version of the evidence set whose hash changes, and no model act clears taint."
artifacts = [{ path = "docs/design.md", section = "The query", sha256 = "8410dd490d7b786dba253422c9967f5caea0eda3bea2cf4905a84aa03dcfcd57" }, { path = "docs/contracts/capture.md", section = "9.3 The person's clearing", sha256 = "883320843ce5eca7a913dab716c032a569d9d055d94103f897849423c3ad5876" }, { path = "rules/evidence.toml", sha256 = "8453735cea30047c6d8e40aba80308b2d57ca839b0c8ba1a65e742ebd8e37c93" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture a_clearing_is_the_person_s_act_alone", by = "local" }, { command = "cargo test --locked -p pneuma-rules --test decide", by = "local" }]
captured = [
  { run = "49676717596", job = "rust", test = "pneuma-capture::capture::a_clearing_is_the_person_s_act_alone", report = "5e597823595189ecb2cbdaba7e45474a7c5be8ee348ef09178a7f5b8f1b91f5c" },
  { run = "49676717596", job = "vectors" },
]
```
