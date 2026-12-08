# E06-T04 · F3.6 pneuma-state replay and properties

## Summary

**Role** engineer. **Target** `replay`, `verify_written`, the order seam and a test binary that encodes due events for comparison across processes, in `pneuma-state`, with section 12 of the state crate contract. **Depends on** [E06-T03](E06-T03-state-fold.md).

## Tasks

1. Write section 12 of the state crate contract.
2. Build `replay(event)`, `verify_written` and the order seam.
3. Test that the incremental fold equals the fold from scratch at every seq, that a second `due_events` at the same seq, period and rule hash is empty, that encoded events are byte-identical across two processes, the shuffle of batch items at fixed seqs, and `verify_written` with planted errors.
4. Add hand-list entries, and run cargo-mutants over the step's diff.
5. Bring the commits to this branch, push them and see CI green.

## Acceptance criteria

- [ ] RULE-06-03. Incremental equals scratch at every seq, and a second due_events is empty.
- [ ] RULE-06-03. Events are byte-identical across processes, shuffle passes, and `verify_written` finds exactly the planted errors.
- [ ] RULE-06-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at a revision that holds F3.6:

```sh
cargo test --locked -p pneuma-state
cargo test --locked --release -p pneuma-state
python3 -B tools/hand_mutants.py state:
git diff 665f331 -- crates/pneuma-state > "${TMPDIR:-/tmp}/f3.6.diff"
cargo mutants -p pneuma-state --in-diff "${TMPDIR:-/tmp}/f3.6.diff"
```

## Notes

Step F3.6 in [foundation-steps.json](../../../../docs/foundation-steps.json) and foundation [5.5](../../../../docs/foundation.md#55-pneuma-state). Section 12 of the state crate contract is on the local main, not in this worktree.

Reading 40, on the local main, finds a second `due_events` that lists more at 2 of 1,237 seqs, where a batch's own link event regraded its pair's records. The reviewer checks it against the acceptance ([finding 02](../findings/02-replay-risk.md)).

## Result

Open. F3.6 is committed on the local main past `665f331` (`42a5e35` to `490c97a`, with `a5f2d75` and `cce1f56` after them when checked on 2026-12-08), not in this worktree and not pushed; its review is pending.

The local main's state crate contract records an F3.6 run of 2026-12-08: T17 to T25 pass, debug and release; the eleven hand entries each fail their test; cargo-mutants over F3.6's diff gave 119 mutants, 100 caught, 19 unviable, none missed or timed out. None of these records is on this branch.
