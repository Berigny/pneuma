# E06-T02 · F3.5a State reference fold and vectors

## Summary

**Role** engineer. **Target** `tools/ref/state.py`, `tools/make_state_vectors.py`, `spikes/vectors/state/` and the state crate contract, sections 1 to 10. **Depends on** [E05-T99](../../epic-05-rule-sets/tickets/E05-T99-finalise.md) and [E03-T99](../../epic-03-profile-and-grades/tickets/E03-T99-finalise.md); inside this plan it is a root task (`no-deps-state-reference-fold`).

## Tasks

1. Write the state crate contract, sections 1 to 10, with its readings.
2. Write the reference fold in standard-library Python with no floating point.
3. Write 25 or more scripted sessions and seeded random logs, and have the generator assert per-seq counts, grades, places, standing and due events before writing.
4. Record question 4's fold part in `docs/decisions.md`.

## Acceptance criteria

- [ ] RULE-06-03. The generator asserts per-seq counts, grades, places, standing and due events over 25 or more scripted sessions and seeded random logs before writing.
- [ ] RULE-06-01. `--check` passes, question 4's fold part is recorded in `docs/decisions.md`, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_state_vectors.py --check
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_state.py
```

## Notes

Step F3.5a in [foundation-steps.json](../../../../docs/foundation-steps.json). The [state crate contract](../../../../docs/contracts/state.md) gives the fold.

Handoffs are whole-epic: this step needs F3.3f ([E05-T06](../../epic-05-rule-sets/tickets/E05-T06-decay-and-six-sets.md)) and F2.1 ([E03-T01](../../epic-03-profile-and-grades/tickets/E03-T01-profile-contract.md)), but the plan waits for E03-T99 and E05-T99.

Question 4's fold part took its default here ([decisions](../../../../docs/decisions.md#defaults-taken), 2026-12-07; state.md reading 30).

## Result

Open. Committed at `3f03077`, `1fade8f`, `8c4deee` and `3367fac`. Pushed to main in the merge `7af4f68`; CI run 48001745889 passed 10 of 10 jobs there. The state review's fixes, `024c855` to `6c87ed4` in three rounds, changed the reference and the vectors too; each round was rechecked, and the last recheck found nothing. The first eleven, to `c98010e`, came in with `7af4f68`, and the rest, `8272ec4` to `6c87ed4`, were pushed to main at `64bdc67`, where CI run 48066842546 passed 10 of 10 jobs. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md). Its fixes to the reference refuse a `received_at` before 1970 (`a57a79a`; one past 9999 was already no CER time), refuse an evidence set whose `day_secs` is not the profile's day (`5c1e5cc`), write each item's seq in the views (`51e97de`), add H50 to H53 (`25fb61c`), and name the files the reference reads (`02e860f`, `d4b041b`). They are committed on main but not yet pushed.

state.md records the run of 2026-12-07: the generator writes the three files after every assertion, `--check` then matches, and the reference's unit tests pass. The vectors now hold 49 scripted sessions and 10 random logs, with 1,349 seqs with events due and 1,602 events; H37 to H45 were added at F3.5b, H46 to H48 by the state review's first fixes and H49 by its third round (`569af93`), through the generator's writer. Since the milestone review's fixes they hold 53 scripted sessions, with 1,394 seqs with events due and 1,653 events, and the refused cases hold Q2-before-1970.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:state-reference-fold"
context = "epic-06"
goal = "The Python state reference folds scripted and random logs, and its vectors are checked before they are written."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-06-03-generator"
says = "The generator asserts per-seq counts, grades, places, standing and due events over 25 or more scripted sessions and seeded random logs before writing."
artifacts = [{ path = "tools/make_state_vectors.py", sha256 = "f246ba30ce10bbaf1b9487c7b69c1e20a355d37ce9176ad45bc5ce6b6e9e6ac3" }, { path = "tools/ref/state.py", sha256 = "beac55fd0520877b8d0aafd3259c7ff14a7134cd5627e1d3746a359b5fcfa7bc" }, { path = "docs/contracts/state.md", section = "8. The vectors", sha256 = "3ff82401b363eb48d7c177d1f017680daa8feca43e7e7d1eb8a193488e98fbd7" }]
checks = [{ command = "python3 -B tools/make_state_vectors.py --check", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_state.py", by = "local" }]
captured = [{ run = "48942257594", job = "vectors" }]

[[claim]]
id = "rule-06-01-ci-green"
says = "--check passes, question 4's fold part is recorded in docs/decisions.md, and CI is green."
artifacts = [{ path = "tools/make_state_vectors.py", sha256 = "f246ba30ce10bbaf1b9487c7b69c1e20a355d37ce9176ad45bc5ce6b6e9e6ac3" }, { path = "docs/decisions.md", sha256 = "4e22a100f33713408c11890fb6159118d49e15a756280e754b1d6269ebdbeb23" }]
checks = [{ command = "python3 -B tools/make_state_vectors.py --check", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "stable" }, { run = "48942257594", job = "macos" }, { run = "48942257594", job = "node" }, { run = "48942257594", job = "vectors" }, { run = "48942257594", job = "msrv" }, { run = "48942257594", job = "deny" }, { run = "48942257594", job = "purity" }, { run = "48942257594", job = "no-network" }, { run = "48942257594", job = "scan" }]
```
