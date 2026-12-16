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

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:state-replay"
context = "epic-06"
goal = "The state fold replays: incremental equals scratch, a re-run writes nothing new, and written events are the same across processes."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-06-03-replay"
says = "Incremental equals scratch at every seq, and a second due_events is empty."
artifacts = [{ path = "crates/pneuma-state/src/replay.rs", sha256 = "00e1bf81e804abf87f44327b32bfd40545a161fa32a587cc8dc2e92e4a34b786" }, { path = "crates/pneuma-state/tests/props.rs", sha256 = "4a197bb256da4ff297052e2454274bb5c60f9cb30afef374305b5dbe10d74de9" }, { path = "docs/contracts/state.md", section = "12.1 Replay", sha256 = "84bc8ed06c072bafa6edcbebea1ed618d637ea719b4b2eb837d68a4ff11ef6ef" }]
checks = [{ command = "cargo test --locked -p pneuma-state", by = "local" }, { command = "cargo test --locked --release -p pneuma-state", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "no-network" }]

[[claim]]
id = "rule-06-03-written"
says = "Events are byte-identical across processes, shuffle passes, and verify_written finds exactly the planted errors."
artifacts = [{ path = "crates/pneuma-state/tests/written.rs", sha256 = "549cc434d703184b86e7f236d4feec953a338095727f11cda73c3cf1d15ba16a" }, { path = "crates/pneuma-state/tests/due_bytes.rs", sha256 = "d47cc80c10d6fa7e8d4ee3f7113f441d35837374e7fb7bd62692d31768bb1790" }, { path = "docs/contracts/state.md", section = "12.2 Written events", sha256 = "d18da08daee2598d8d2fc5508e06fb7c78e470804c09c73babe35a5d2a57e761" }]
checks = [{ command = "cargo test --locked -p pneuma-state", by = "local" }, { command = "cargo test --locked --release -p pneuma-state", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "no-network" }]

[[claim]]
id = "rule-06-01-mutants"
says = "Zero unexplained mutants, and CI is green."
artifacts = [{ path = "docs/contracts/state.md", section = "cargo-mutants", sha256 = "9bf2258456e2360724f718050460e2280c8632d0a6aecfb6da162030b7147df3" }]
checks = [{ command = "python3 -B tools/hand_mutants.py state:", by = "local" }, { command = "git diff 665f331 -- crates/pneuma-state > \"${TMPDIR:-/tmp}/f3.6.diff\"", by = "local" }, { command = "cargo mutants -p pneuma-state --in-diff \"${TMPDIR:-/tmp}/f3.6.diff\"", by = "local" }]
captured = []
```
