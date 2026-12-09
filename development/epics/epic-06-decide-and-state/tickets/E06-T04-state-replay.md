# E06-T04 · F3.6 pneuma-state replay and properties

## Summary

**Role** engineer. **Target** `replay`, `verify_written`, the order seam and a test binary that encodes due events for comparison across processes, in `pneuma-state`, with section 12 of the state crate contract. **Depends on** [E06-T03](E06-T03-state-fold.md).

## Tasks

1. Write section 12 of the state crate contract.
2. Build `replay(event)`, `verify_written` and the order seam.
3. Test that the incremental fold equals the fold from scratch at every seq, that a second `due_events` at the same seq, period and rule hash is empty, that encoded events are byte-identical across two processes, the shuffle of batch items at fixed seqs, and `verify_written` with planted errors.
4. Add hand-list entries, and run cargo-mutants over the step's diff.
5. Push the commits and see CI green.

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

Step F3.6 in [foundation-steps.json](../../../../docs/foundation-steps.json) and foundation [5.5](../../../../docs/foundation.md#55-pneuma-state). The [state crate contract](../../../../docs/contracts/state.md#12-replay-and-properties), section 12, gives replay and its properties.

Reading 40 is resolved. Since `2f31c02`, `due_events` lists a relink's recount itself, in the same list, folded over a copy of the fold in a write batch of its own and read at the head; once its events are written, a second `due_events` at the new head, in the same period under the same sets, lists nothing, as foundation 5.5 says. A relink and its recount are one list, read at one seq and written in one write batch: 5 of the vectors' 1,349 seqs with events due hold one, two of them in H49, a note linked in its own write batch (`569af93`). `docs/decisions.md` records it as a check of the plan ("A second list of due events", 2026-12-08): foundation 5.5 holds as written. Before, a second `due_events` listed more at 2 of 1,237 seqs at `cce1f56`, at 3 of 1,292 at `67fb234` and at 3 of 1,325 once H48 was added (`0ba9f09`). The reviewer still reviews CLAIM-06-01 at E06-T99 ([finding 02](../findings/02-replay-risk.md)).

## Result

Open. Committed past `665f331` at `42a5e35` to `490c97a`, with `a5f2d75` and `cce1f56` after them, and the state review's fixes at `024c855` to `6c87ed4`, in three rounds. Pushed to main in the merge `7af4f68`, with the fixes to `c98010e`; CI run 48001745889 passed 10 of 10 jobs there. The rest of the fixes were pushed to main at `64bdc67`, where CI run 48066842546 passed 10 of 10 jobs. Each round was rechecked, and the last recheck found nothing. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md). Its fixes, `02e860f` to `6f8a333` with the recheck's `d4b041b`, are committed on main but not yet pushed.

The state crate contract records an F3.6 run of 2026-12-08: T17 to T25 pass, debug and release; the eleven hand entries each fail their test; cargo-mutants over F3.6's diff gave 119 mutants, 100 caught, 19 unviable, none missed or timed out. It also records the run after the fixes' third round, the same day: T17 to T26 pass, debug and release, and the fold one item at a time equals the scratch fold at every seq of the 49 scripted sessions and 10 random logs; three processes encode the same 1,602 events; and the state crate's 32 hand entries each fail their test. After the milestone review's fixes, T17 holds at every seq of 53 scripted sessions and 10 random logs, three processes encode the same 1,653 events, and the state crate's 40 hand entries each fail their test.
