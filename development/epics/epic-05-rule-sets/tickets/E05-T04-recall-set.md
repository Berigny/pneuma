# E05-T04 · F3.3d The recall set with the abstain order

## Summary

**Role** engineer. **Target** the final `rules/recall.toml`, with the abstain order as outranking data, and `spikes/vectors/decide/recall.json`. **Depends on** [E05-T01](E05-T01-decide-reference-and-place-set.md).

## Tasks

1. Finalise the recall set, with the abstain order of question 15 as outranking data.
2. Write L1-L8, and run them in Python and Rust.
3. Run removal and shuffle on the set.

## Acceptance criteria

- [ ] RULE-05-02. L1-L8 hold in Python and Rust.
- [ ] RULE-05-02. Removal and shuffle pass.
- [ ] RULE-05-01. CI is green, and question 15's default is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_decide_vectors.py --check
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_decide.py
cargo test --locked -p pneuma-rules --test decide --test shipped
```

## Notes

Step F3.3d in [foundation-steps.json](../../../../docs/foundation-steps.json). The [decide crate contract](../../../../docs/contracts/decide.md#65-the-abstain-order), section 6.5, gives the abstain order.

Question 15's default was taken on 2026-12-06 ([decisions](../../../../docs/decisions.md#defaults-taken-1)).

## Result

Open. Committed at `f854a58` and `4e58f58`. Pushed to main in the merge `7af4f68`; CI run 48001745889 passed 10 of 10 jobs there. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md). It found nothing in the recall set itself; D28's near misses, L1's among them, now also go through the reference (`b1c44a5`), committed on main but not yet pushed.

The review's fixes, `a1369a6` to `6efd922`, are recorded in the decide crate contract ([finding 02](../findings/02-review-fixes.md)). decide.md records that the 34 recall cases were rebuilt from batches through the builder, and thirteen cases were added.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:recall-set"
context = "epic-05"
goal = "The recall set decides its named cases the same in Python and Rust."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-05-02-recall-cases"
says = "L1-L8 hold in Python and Rust."
artifacts = [{ path = "rules/recall.toml", sha256 = "bd1617a6b64d2f3f398281f205ed6563a3f4421bdf66dc3c8dfb2efdc39b0324" }, { path = "crates/pneuma-rules/tests/decide.rs", sha256 = "ed6b847672e936483c7030fda03ff81403db0bc22903559a7b2342361786aa15" }, { path = "docs/contracts/decide.md", section = "6. The recall set", sha256 = "02f3d7ee566baeace6103fbd6efe732ecff65561eddef561a5ab3f1bd761462c" }]
checks = [{ command = "python3 -B tools/make_decide_vectors.py --check", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_decide.py", by = "local" }, { command = "cargo test --locked -p pneuma-rules --test decide --test shipped", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "vectors" }]

[[claim]]
id = "rule-05-02-recall-removal-and-shuffle"
says = "Removal and shuffle pass."
artifacts = [{ path = "crates/pneuma-rules/tests/shipped.rs", sha256 = "bc5c9a01531fbab71e1d21d15e692bec792b3486749b554cf12a8bdded6e5b39" }, { path = "docs/contracts/decide.md", section = "1.3 Removal", sha256 = "95d2e8c11a14d8fd1e17e2bba87eae3f06529e55da8b49e6e7fb56613f0ad206" }, { path = "docs/contracts/decide.md", section = "1.4 Order", sha256 = "035387c2a43060561af52910b42aea37d7c1247c2c3a0aa7c3d0b92aaf5271a9" }]
checks = [{ command = "cargo test --locked -p pneuma-rules --test decide --test shipped", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }]

[[claim]]
id = "rule-05-01-ci-green"
says = "CI is green, and question 15's default is recorded in docs/decisions.md."
artifacts = [{ path = "tools/make_decide_vectors.py", sha256 = "3f526807d49ac228e9bad4643415341894bfac620e195f17891973dc62158764" }, { path = "docs/decisions.md", sha256 = "4e22a100f33713408c11890fb6159118d49e15a756280e754b1d6269ebdbeb23" }]
checks = [{ command = "python3 -B tools/make_decide_vectors.py --check", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "stable" }, { run = "48942257594", job = "macos" }, { run = "48942257594", job = "node" }, { run = "48942257594", job = "vectors" }, { run = "48942257594", job = "msrv" }, { run = "48942257594", job = "deny" }, { run = "48942257594", job = "purity" }, { run = "48942257594", job = "no-network" }, { run = "48942257594", job = "scan" }]
```
