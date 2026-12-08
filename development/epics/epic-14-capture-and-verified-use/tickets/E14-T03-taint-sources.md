# E14-T03 · F8.1c Taint sources: ToolUsed, taint_sources and taint events

## Summary

**Role** engineer. **Target** `ToolUse`, the `ToolUsed` event and `taint` events in `pneuma-capture`, with the taint-source vectors. **Depends on** [E14-T01](E14-T01-turn-close.md).

## Tasks

1. Add `ToolUse { session, turn, kind: ToolKind }` and the `ToolUsed` event, which reports a tool call by kind and never its content.
2. Map each client's hook tool names to the six kinds of the evidence set's `tool` enum, and refuse a tool of no kind.
3. Write a `taint` event for the session from the seq of a `ToolUsed` whose kind is in `taint_sources`. Every reply closed after it is tainted to the session's end, and replies closed before it are not.
4. Write the taint-source vectors: a read before a reply taints it, the same read after the reply taints the next, a kind not in the list taints nothing, and a changed list is a new rule version.
5. Record the tool-name mapping.

## Acceptance criteria

- [ ] RULE-14-05. The taint-source vectors pass.
- [ ] RULE-14-05. A changed `taint_sources` list changes the evidence set's hash, so it is a new rule version.
- [ ] RULE-14-05. A kind not in the list writes no taint event, and taint lasts to the session's end.
- [ ] RULE-14-01. Zero unexplained mutants, CI is green, the capture generator's `--check` passes, and the tool-name mapping is recorded in `docs/decisions.md`.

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

Clearing taint is not in the foundation ([question 17](../../../../docs/foundation.md#12-open-questions-for-the-owner)).

## Result

Pending. Ticket verification not run.
