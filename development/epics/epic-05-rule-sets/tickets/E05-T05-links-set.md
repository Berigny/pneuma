# E05-T05 · F3.3e The links set

## Summary

**Role** engineer. **Target** the final `rules/links.toml`, with the shared-kind rule dormant, and `spikes/vectors/decide/links.json`. **Depends on** [E05-T01](E05-T01-decide-reference-and-place-set.md).

## Tasks

1. Finalise the links set, with the shared-kind rule dormant until kinds exist.
2. Write N1-N7, and run them in Python and Rust.
3. Run removal and shuffle on the set.

## Acceptance criteria

- [ ] RULE-05-02. N1-N7 hold in Python and Rust, with the shared-kind rule dormant.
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

Step F3.3e in [foundation-steps.json](../../../../docs/foundation-steps.json). The [decide crate contract](../../../../docs/contracts/decide.md#7-the-links-set), section 7, gives the set.

Question 19's relinking default, taken on 2026-12-06 ([decisions](../../../../docs/decisions.md#defaults-taken-1)), keeps the shared-kind rule dormant.

## Result

Open. Committed at `6f809f1` and `44308da`. Pushed to main in the merge `7af4f68`; CI run 48001745889 passed 10 of 10 jobs there. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md). Its fix to this step, `6be7d97`, adds N5-tainted and N5-second-tainted, moved links whose first or second record is tainted, with two hand mutants. It is committed on main but not yet pushed.

The review's fixes, `a1369a6` to `6efd922`, are recorded in the decide crate contract ([finding 02](../findings/02-review-fixes.md)). decide.md records that the 25 links cases were rebuilt from batches through the builder, and thirteen cases were added.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:links-set"
context = "epic-05"
goal = "The links set decides its named cases the same in Python and Rust."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-05-02-links-cases"
says = "N1-N7 hold in Python and Rust, with the shared-kind rule dormant."
artifacts = [{ path = "rules/links.toml", sha256 = "ef229a5987f7fa85b56189463d0edd0cb72a5e610fb3b4eeb60ac228cd786610" }, { path = "crates/pneuma-rules/tests/decide.rs", sha256 = "ed6b847672e936483c7030fda03ff81403db0bc22903559a7b2342361786aa15" }, { path = "docs/contracts/decide.md", section = "7. The links set", sha256 = "fe55ec4c22e58e1eb61eb7a2bb5d536bffc5bcffcdee0394c9a4d663a2646366" }]
checks = [{ command = "python3 -B tools/make_decide_vectors.py --check", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_decide.py", by = "local" }, { command = "cargo test --locked -p pneuma-rules --test decide --test shipped", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "vectors" }]

[[claim]]
id = "rule-05-02-links-removal-and-shuffle"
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
