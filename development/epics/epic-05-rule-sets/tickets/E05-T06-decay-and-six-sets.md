# E05-T06 · F3.3f The decay parameters and the six sets together

## Summary

**Role** engineer. **Target** `rules/decay.toml` (parameters only), the combined check over the six sets, and hand-mutant entries for rule text. **Depends on** [E05-T02](E05-T02-evidence-set.md), [E05-T03](E05-T03-standing-set.md), [E05-T04](E05-T04-recall-set.md) and [E05-T05](E05-T05-links-set.md).

## Tasks

1. Finalise the decay set, parameters only.
2. Check that every part of every set changes some named case, across all six sets.
3. Run `pneuma-scan rules` over the six sets.
4. Add hand mutants for rule text, each with the case that must fail.

## Acceptance criteria

- [ ] RULE-05-03. Every part of every set changes some case.
- [ ] RULE-05-03. pneuma-scan rules passes. The hand mutants for rule text fail their cases.
- [ ] RULE-05-01. `--check` passes and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_decide_vectors.py --check
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_decide.py
cargo test --locked -p pneuma-rules --test decide --test shipped
cargo run --locked -p pneuma-scan -- rules
python3 -B tools/hand_mutants.py --check
python3 -B tools/hand_mutants.py
```

## Notes

Step F3.3f in [foundation-steps.json](../../../../docs/foundation-steps.json). The [decide crate contract](../../../../docs/contracts/decide.md#8-the-six-sets-together), section 8, gives U1, U2 and the hand list.

## Result

Open. Committed at `8e52404` and `ffed0d8`. Pushed to main in the merge `7af4f68`; CI run 48001745889 passed 10 of 10 jobs there. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md). Its fixes to this step check that the at-once shuffle moves every list (`b5a9dc0`, `272a831`), give the decay set's guard a fixture of its own (`dd6c70e`) and correct reason.md reading 54 on the fate step's cost (`c79c6d7`). They are committed on main but not yet pushed.

The review's fixes, `a1369a6` to `6efd922`, are recorded in the decide crate contract ([finding 02](../findings/02-review-fixes.md)). decide.md records the local checks: the generator asserts U1 and U2 before writing `sets.json`; `pneuma-scan rules` passed on the six sets; `tools/hand_mutants.py`, run over the list's 102 `rules/` entries, killed each. The milestone review's fixes add six `rules/` entries, 108 in all, and the six are killed.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:decay-and-six-sets"
context = "epic-05"
goal = "The decay set is final, and every part of the six sets changes some case."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-05-03-every-part"
says = "Every part of every set changes some case."
artifacts = [{ path = "crates/pneuma-rules/tests/shipped.rs", sha256 = "bc5c9a01531fbab71e1d21d15e692bec792b3486749b554cf12a8bdded6e5b39" }, { path = "docs/contracts/decide.md", section = "8. The six sets together", sha256 = "c9c2162d77d6c9972feba365eaf6136b4bcaaf4767601194df8b7d80a165aa9f" }]
checks = [{ command = "cargo test --locked -p pneuma-rules --test decide --test shipped", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }]

[[claim]]
id = "rule-05-03-scan-and-hand-mutants"
says = "pneuma-scan rules passes. The hand mutants for rule text fail their cases."
artifacts = [{ path = "rules/decay.toml", sha256 = "17920885244d031ba2b80a9774c576625897e4874392013a9482cb670d73c268" }, { path = "tools/hand_mutants.toml", sha256 = "839a6e0ee78eea593cd6fb0527cddc99f72512515007ef99a04335ed849d1eb4" }]
checks = [{ command = "cargo run --locked -p pneuma-scan -- rules", by = "local" }, { command = "python3 -B tools/hand_mutants.py --check", by = "local" }, { command = "python3 -B tools/hand_mutants.py", by = "local" }]
captured = []

[[claim]]
id = "rule-05-01-ci-green"
says = "--check passes and CI is green."
artifacts = [{ path = "tools/make_decide_vectors.py", sha256 = "3f526807d49ac228e9bad4643415341894bfac620e195f17891973dc62158764" }]
checks = [{ command = "python3 -B tools/make_decide_vectors.py --check", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "stable" }, { run = "48942257594", job = "macos" }, { run = "48942257594", job = "node" }, { run = "48942257594", job = "vectors" }, { run = "48942257594", job = "msrv" }, { run = "48942257594", job = "deny" }, { run = "48942257594", job = "purity" }, { run = "48942257594", job = "no-network" }, { run = "48942257594", job = "scan" }]
```
