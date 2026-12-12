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

Pending. Ticket verification not run.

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
says = "The taint-source vectors pass and a changed list is a new rule version."
artifacts = []
checks = [{ command = "python3 -B tools/make_capture_vectors.py --check", by = "local" }]
captured = []

[[claim]]
id = "rule-14-05-flag"
says = "A model's flag taints only its own session and never clears taint."
artifacts = [{ path = "docs/design.md", section = "Write tools" }]
checks = []
captured = []

[[claim]]
id = "rule-14-05-clear"
says = "Only the person's clearing lifts a turn's taint, as an overturn condition."
artifacts = [{ path = "docs/design.md", section = "The query" }]
checks = []
captured = []
```
