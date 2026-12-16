# E05-T01 · F3.3a Python decide reference, shared fact builders and the place set

## Summary

**Role** engineer. **Target** `tools/ref/decide.py` with the shared fact builders, `tools/make_decide_vectors.py`, the final `rules/place.toml` and `spikes/vectors/decide/place.json`. **Depends on** [E02-T99](../../epic-02-rule-engine/tickets/E02-T99-finalise.md), [E03-T99](../../epic-03-profile-and-grades/tickets/E03-T99-finalise.md) and [E04-T99](../../epic-04-place-and-match/tickets/E04-T99-finalise.md); inside this plan it is a root task (`no-deps-decide-reference-and-place-set`).

## Tasks

1. Write sections 1 to 3 of the decide crate contract, the Python reference and the shared fact builders.
2. Finalise `rules/place.toml`, with `record_session` and the other-session overturn.
3. Write P1-P9, and run them through the Python engine and through `pneuma-rules` on fact fixtures.
4. Run removal and shuffle on the set.

## Acceptance criteria

- [ ] RULE-05-02. P1-P9 hold in Python and through pneuma-rules.
- [ ] RULE-05-02. Removal and shuffle pass on the set.
- [ ] RULE-05-01. `--check` passes and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_decide_vectors.py --check
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_decide.py
cargo test --locked -p pneuma-rules --test decide --test shipped
```

## Notes

Step F3.3a in [foundation-steps.json](../../../../docs/foundation-steps.json) and foundation [5.4](../../../../docs/foundation.md#54-pneuma-decide-named-cases). The [decide crate contract](../../../../docs/contracts/decide.md), sections 1 to 3, gives the builders and the place set.

Handoffs are whole-epic: this step needs F1.5, F2.4 and only F3.1 of Epic 04 ([E04-T01](../../epic-04-place-and-match/tickets/E04-T01-place-crate.md)), but the plan waits for E02-T99, E03-T99 and E04-T99.

## Result

Open. Committed at `73b4978`, `f85ee48` and `8f3fd4c`. Pushed to main in the merge `7af4f68`; CI run 48001745889 passed 10 of 10 jobs there. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md). Its fixes to this step add place cases where two conditions overturn one claim (`6be7d97`), send D28's near misses through the reference (`b1c44a5`) and check that the generator's order helpers move every list (`b5a9dc0`). They are committed on main but not yet pushed.

The review's fixes, `a1369a6` to `6efd922`, are recorded in the decide crate contract ([finding 02](../findings/02-review-fixes.md)). decide.md records the local checks: the 37 place cases F1.5 wrote by hand were rebuilt from batches through the builders and gave the same facts, held atoms and why-not queries, and five cases were added.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:decide-reference-and-place-set"
context = "epic-05"
goal = "The Python decide reference and its fact builders decide the place set's named cases as pneuma-rules does."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-05-02-place-cases"
says = "P1-P9 hold in Python and through pneuma-rules."
artifacts = [{ path = "tools/ref/decide.py", sha256 = "41c08096cb1df5a30f70b9b242a6c1ff1d07d1b57a92c34c527cd044b3c6cff7" }, { path = "rules/place.toml", sha256 = "f3cf4d3d40cdf8450f0ab7ecb81572d43eb04fd61ad87a6bca78de3738f44f82" }, { path = "crates/pneuma-rules/tests/decide.rs", sha256 = "ed6b847672e936483c7030fda03ff81403db0bc22903559a7b2342361786aa15" }, { path = "docs/contracts/decide.md", section = "3. The place set", sha256 = "56d6505cfaa6906f1d0e03860cae9daa086ffb334e627889724d3682b6c40256" }]
checks = [{ command = "python3 -B tools/make_decide_vectors.py --check", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_decide.py", by = "local" }, { command = "cargo test --locked -p pneuma-rules --test decide --test shipped", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "vectors" }]

[[claim]]
id = "rule-05-02-place-removal-and-shuffle"
says = "Removal and shuffle pass on the set."
artifacts = [{ path = "crates/pneuma-rules/tests/shipped.rs", sha256 = "bc5c9a01531fbab71e1d21d15e692bec792b3486749b554cf12a8bdded6e5b39" }, { path = "docs/contracts/decide.md", section = "1.3 Removal", sha256 = "95d2e8c11a14d8fd1e17e2bba87eae3f06529e55da8b49e6e7fb56613f0ad206" }, { path = "docs/contracts/decide.md", section = "1.4 Order", sha256 = "035387c2a43060561af52910b42aea37d7c1247c2c3a0aa7c3d0b92aaf5271a9" }]
checks = [{ command = "cargo test --locked -p pneuma-rules --test decide --test shipped", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }]

[[claim]]
id = "rule-05-01-ci-green"
says = "--check passes and CI is green."
artifacts = [{ path = "tools/make_decide_vectors.py", sha256 = "3f526807d49ac228e9bad4643415341894bfac620e195f17891973dc62158764" }]
checks = [{ command = "python3 -B tools/make_decide_vectors.py --check", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "stable" }, { run = "48942257594", job = "macos" }, { run = "48942257594", job = "node" }, { run = "48942257594", job = "vectors" }, { run = "48942257594", job = "msrv" }, { run = "48942257594", job = "deny" }, { run = "48942257594", job = "purity" }, { run = "48942257594", job = "no-network" }, { run = "48942257594", job = "scan" }]
```
