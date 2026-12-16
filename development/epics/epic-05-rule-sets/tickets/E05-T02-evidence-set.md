# E05-T02 · F3.3b The evidence set with taint sources

## Summary

**Role** engineer. **Target** the final `rules/evidence.toml` with its `taint_sources` parameter, and `spikes/vectors/decide/evidence.json`. **Depends on** [E05-T01](E05-T01-decide-reference-and-place-set.md).

## Tasks

1. Finalise the evidence set, with `taint_sources`, an enum list of tool kinds.
2. Write V1-V9, and run them in Python and Rust.
3. Check that a changed `taint_sources` list changes the set's hash.
4. Run removal and shuffle on the set.

## Acceptance criteria

- [ ] RULE-05-02. V1-V9 hold in Python and Rust.
- [ ] RULE-05-02. Removal and shuffle pass.
- [ ] RULE-05-01. CI is green, and question 17's default is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_decide_vectors.py --check
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_decide.py
cargo test --locked -p pneuma-rules --test decide --test shipped
```

## Notes

Step F3.3b in [foundation-steps.json](../../../../docs/foundation-steps.json). The [decide crate contract](../../../../docs/contracts/decide.md#4-the-evidence-set), section 4, gives the set.

Question 17, clearing taint, took its default here ([decisions](../../../../docs/decisions.md#defaults-taken), 2026-12-07; decide.md reading 17).

## Result

Open. Committed at `fca478e`, `2b0047c`, `a5ab234` and `a6b0e8a`. Pushed to main in the merge `7af4f68`; CI run 48001745889 passed 10 of 10 jobs there. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md). Its fix to this step, `ce73d2f`, refuses a tainted or pasted reply's own citation, as foundation 3.3 and 5.9 say: the evidence set has a new hash, and V3, V4 and five other cases changed. It is committed on main but not yet pushed.

The review's fixes, `a1369a6` to `6efd922`, are recorded in the decide crate contract ([finding 02](../findings/02-review-fixes.md)). decide.md records that the 28 evidence cases F1.5 and gate A wrote by hand were rebuilt from batches through the builder, each under its name, and fifteen cases were added.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:evidence-set"
context = "epic-05"
goal = "The evidence set decides its named cases, taint sources included, the same in Python and Rust."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-05-02-evidence-cases"
says = "V1-V9 hold in Python and Rust."
artifacts = [{ path = "rules/evidence.toml", sha256 = "a0969fe7efd6168749b1ac152250eeafa49cc5c6d1a868571cc9aa98829e9ab3" }, { path = "crates/pneuma-rules/tests/decide.rs", sha256 = "ed6b847672e936483c7030fda03ff81403db0bc22903559a7b2342361786aa15" }, { path = "docs/contracts/decide.md", section = "4. The evidence set", sha256 = "5017e1b4cb09a22aa0595e57a5e5f47fd658a3dec5d25132ff8d02b5db15d280" }]
checks = [{ command = "python3 -B tools/make_decide_vectors.py --check", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_decide.py", by = "local" }, { command = "cargo test --locked -p pneuma-rules --test decide --test shipped", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "vectors" }]

[[claim]]
id = "rule-05-02-evidence-removal-and-shuffle"
says = "Removal and shuffle pass."
artifacts = [{ path = "crates/pneuma-rules/tests/shipped.rs", sha256 = "bc5c9a01531fbab71e1d21d15e692bec792b3486749b554cf12a8bdded6e5b39" }, { path = "docs/contracts/decide.md", section = "1.3 Removal", sha256 = "95d2e8c11a14d8fd1e17e2bba87eae3f06529e55da8b49e6e7fb56613f0ad206" }, { path = "docs/contracts/decide.md", section = "1.4 Order", sha256 = "035387c2a43060561af52910b42aea37d7c1247c2c3a0aa7c3d0b92aaf5271a9" }]
checks = [{ command = "cargo test --locked -p pneuma-rules --test decide --test shipped", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }]

[[claim]]
id = "rule-05-01-ci-green"
says = "CI is green, and question 17's default is recorded in docs/decisions.md."
artifacts = [{ path = "tools/make_decide_vectors.py", sha256 = "3f526807d49ac228e9bad4643415341894bfac620e195f17891973dc62158764" }, { path = "docs/decisions.md", sha256 = "4e22a100f33713408c11890fb6159118d49e15a756280e754b1d6269ebdbeb23" }]
checks = [{ command = "python3 -B tools/make_decide_vectors.py --check", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "stable" }, { run = "48942257594", job = "macos" }, { run = "48942257594", job = "node" }, { run = "48942257594", job = "vectors" }, { run = "48942257594", job = "msrv" }, { run = "48942257594", job = "deny" }, { run = "48942257594", job = "purity" }, { run = "48942257594", job = "no-network" }, { run = "48942257594", job = "scan" }]
```
