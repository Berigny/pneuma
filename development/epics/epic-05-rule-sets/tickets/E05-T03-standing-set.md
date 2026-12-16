# E05-T03 · F3.3c The standing set

## Summary

**Role** engineer. **Target** the final `rules/standing.toml` and `spikes/vectors/decide/standing.json`. **Depends on** [E05-T01](E05-T01-decide-reference-and-place-set.md) and [E03-T99](../../epic-03-profile-and-grades/tickets/E03-T99-finalise.md).

## Tasks

1. Finalise the standing set.
2. Write W1-W8, and run them in Python and Rust.
3. Run removal and shuffle on the set.

## Acceptance criteria

- [ ] RULE-05-02. W1-W8 hold in Python and Rust.
- [ ] RULE-05-02. Removal and shuffle pass.
- [ ] RULE-05-01. `--check` passes and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_decide_vectors.py --check
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_decide.py
cargo test --locked -p pneuma-rules --test decide --test shipped
```

## Notes

Step F3.3c in [foundation-steps.json](../../../../docs/foundation-steps.json). The [decide crate contract](../../../../docs/contracts/decide.md#5-the-standing-set), section 5, gives the set; the [grades crate contract](../../../../docs/contracts/grades.md) applies its `demoted` and `disputed`.

Handoffs are whole-epic: this step needs F3.3a and only F2.4 of Epic 03 ([E03-T04](../../epic-03-profile-and-grades/tickets/E03-T04-grades-contract.md)), and the plan takes the whole Epic 03 handoff.

## Result

Open. Committed at `d769f50` and `19a55e0`. Pushed to main in the merge `7af4f68`; CI run 48001745889 passed 10 of 10 jobs there. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md). Its fixes to this step add W8-retracted, a supersession two conditions refuse (`6be7d97`), and call question 5's sixth reading the owner's decision in the set's comment on `thin` (`02bdead`). They are committed on main but not yet pushed.

The review's fixes, `a1369a6` to `6efd922`, are recorded in the decide crate contract ([finding 02](../findings/02-review-fixes.md)). decide.md records that the 16 standing cases were rebuilt from batches through the builder, and nine cases were added.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:standing-set"
context = "epic-05"
goal = "The standing set decides its named cases the same in Python and Rust."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-05-02-standing-cases"
says = "W1-W8 hold in Python and Rust."
artifacts = [{ path = "rules/standing.toml", sha256 = "b030383737d7936defe79d8e7b15ff2e44c5b2ae388d6c6f96064aae08a93dc6" }, { path = "crates/pneuma-rules/tests/decide.rs", sha256 = "ed6b847672e936483c7030fda03ff81403db0bc22903559a7b2342361786aa15" }, { path = "docs/contracts/decide.md", section = "5. The standing set", sha256 = "c025f745b9b9f3f0faf69d3481277214e0d04be87c3bcbe1941e0a1ddfeee87a" }]
checks = [{ command = "python3 -B tools/make_decide_vectors.py --check", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_decide.py", by = "local" }, { command = "cargo test --locked -p pneuma-rules --test decide --test shipped", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "vectors" }]

[[claim]]
id = "rule-05-02-standing-removal-and-shuffle"
says = "Removal and shuffle pass."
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
