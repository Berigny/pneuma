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

- [ ] RULE-14-05. The taint-source vectors pass.
- [ ] RULE-14-05. A changed `taint_sources` list changes the evidence set's hash, so it is a new rule version.
- [ ] RULE-14-05. A kind not in the list writes no taint event, and taint lasts to the session's end.
- [ ] RULE-14-01. Zero unexplained mutants, CI is green, the capture generator's `--check` passes, and the tool-name mapping is recorded in `docs/decisions.md`.
- [ ] RULE-14-05. A model's flag taints only its own session from the flagged turn, and never clears taint or lowers a grade.
- [ ] RULE-14-05. The person's clearing lifts that turn's taint at the next recount, as a new version of the evidence set whose hash changes, and no model act clears taint.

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

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:taint-sources"
context = "epic-14"
goal = "Taint comes from listed tool reads and a model's flag on its own session, and only the person clears it."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-14-05"
says = "The taint-source vectors pass."
artifacts = [{ path = "docs/contracts/capture.md", section = "9.1 A tool of a taint source" }, { path = "spikes/vectors/capture/turns.json" }, { path = "crates/pneuma-capture/tests/vectors.rs" }]
checks = [{ command = "python3 -B tools/make_capture_vectors.py --check", by = "local" }, { command = "cargo test --locked -p pneuma-capture --test vectors", by = "local" }]
captured = []

[[claim]]
id = "rule-14-05-hash"
says = "A changed taint_sources list changes the evidence set's hash, so it is a new rule version."
artifacts = [{ path = "crates/pneuma-capture/tests/capture.rs" }, { path = "spikes/vectors/decide/evidence.json" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture a_changed_taint_list_is_a_new_rule_version", by = "local" }, { command = "python3 -B tools/make_decide_vectors.py --check", by = "local" }]
captured = []

[[claim]]
id = "rule-14-05-kinds"
says = "A kind not in the list writes no taint event, and taint lasts to the session's end."
artifacts = [{ path = "docs/contracts/capture.md", section = "9.4 Hook tool names" }, { path = "crates/pneuma-capture/src/capturer/taint.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture a_taint_source_s_tool_writes_its_taint_at_once", by = "local" }]
captured = []

[[claim]]
id = "rule-14-01-mutants"
says = "Zero unexplained mutants, CI is green, the capture generator's --check passes, and the tool-name mapping is recorded."
artifacts = [{ path = "docs/contracts/capture.md", section = "Mutants" }, { path = "docs/decisions.md", section = "Readings of taint sources" }, { path = "tools/hand_mutants.toml" }]
checks = [{ command = "cargo mutants --in-diff", by = "local" }]
captured = []

[[claim]]
id = "rule-14-05-flag"
says = "A model's flag taints only its own session from the flagged turn, and never clears taint or lowers a grade."
artifacts = [{ path = "docs/design.md", section = "Write tools" }, { path = "docs/contracts/capture.md", section = "9.2 A model's flag" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture a_flag_names_a_turn_of_its_own_session", by = "local" }]
captured = []

[[claim]]
id = "rule-14-05-clear"
says = "The person's clearing lifts that turn's taint at the next recount, as a new version of the evidence set whose hash changes, and no model act clears taint."
artifacts = [{ path = "docs/design.md", section = "The query" }, { path = "docs/contracts/capture.md", section = "9.3 The person's clearing" }, { path = "rules/evidence.toml" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture a_clearing_is_the_person_s_act_alone", by = "local" }, { command = "cargo test --locked -p pneuma-rules --test decide", by = "local" }]
captured = []
```
