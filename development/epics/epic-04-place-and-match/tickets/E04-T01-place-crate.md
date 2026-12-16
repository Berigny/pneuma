# E04-T01 · F3.1 pneuma-place with contract and vectors

## Summary

**Role** engineer. **Target** `docs/contracts/place.md`, `tools/ref/place.py`, `spikes/vectors/place/{defaults,evidences,counts}.json` and `crates/pneuma-place`. **Depends on** [E01-T99](../../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md); inside this plan it is a root task (`no-deps-place-crate`).

## Tasks

1. Write the place crate contract, the Python reference and the vectors: every type list entry, several parts, an unknown media type and synthetic open blends.
2. Write `default_place` taking `&Open`: the smallest open pair or trio covering every mode, then the lowest block; else the first mode in block order, with the rest in "also".
3. Write `evidences`, `unmet_pairs`, `uncovered` and `TypeRule::ALL` with its removal.
4. Make every shipped call pass `Open::none()`, and guard it.

## Acceptance criteria

- [ ] RULE-04-02. Defaults for every type. Any open blend covering all modes is chosen, smallest first.
- [ ] RULE-04-02. Also modes opposite the place never count as unmet. Shipped calls pass `Open::none()`.
- [ ] RULE-04-02. TypeRule removal passes.
- [ ] RULE-04-01. Zero unexplained mutants, CI is green, and question 21's default is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_place_vectors.py --check
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_place.py
cargo test --locked -p pneuma-place
python3 -B tools/hand_mutants.py placement
cargo mutants -p pneuma-place
```

## Notes

Step F3.1 in [foundation-steps.json](../../../../docs/foundation-steps.json). The [place crate contract](../../../../docs/contracts/place.md), sections 1 to 4 and 7, gives the crate; section 7 covers open sets in shipped code.

Question 21 took its default here ([decisions](../../../../docs/decisions.md#defaults-taken), 2026-12-07; [finding 03](../findings/03-taken-defaults.md)).

## Result

Open. Committed at `596bbad`, `adb9dd0`, `174802e` and `a0e8d4c`. Pushed to main in the merge `7af4f68`; CI run 48001745889 passed 10 of 10 jobs there. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md). Its fixes to this step are text: place.md's run time and reading 20 (`7aca702`, `00eff07`) and the guard test's comment (`65e8831`). They are committed on main but not yet pushed.

The review's fixes, `69f6201`, `6ddd521`, `20dcb2c`, `56a3180` and `af88422`, are recorded in the place crate contract by `963d13e` ([finding 02](../findings/02-review-fixes.md)). place.md records the local checks: the crate reads every case of the three files and checks every `without` outcome, and `tools/hand_mutants.py placement` killed the step's five entries.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:place-crate"
context = "epic-04"
goal = "pneuma-place gives every type a default place and counts unmet pairs as the contract says."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-04-02-defaults"
says = "Defaults for every type. Any open blend covering all modes is chosen, smallest first."
artifacts = [{ path = "crates/pneuma-place/src/place.rs", sha256 = "3ef3c82adcc054fb9fcb8ddf025ec28b1c5bf552c6897d7ab26c8c3c6be8db66" }, { path = "docs/contracts/place.md", section = "2. The default place", sha256 = "8ae1da02ffb680a6407a33b086a3cd662250b871fe992fce94f3975f1fca3d51" }]
checks = [{ command = "python3 -B tools/make_place_vectors.py --check", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_place.py", by = "local" }, { command = "cargo test --locked -p pneuma-place", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "vectors" }]

[[claim]]
id = "rule-04-02-also-modes"
says = "Also modes opposite the place never count as unmet. Shipped calls pass Open::none()."
artifacts = [{ path = "crates/pneuma-place/tests/shipped.rs", sha256 = "dc5175ec34fe6a36776072250bd53141235737c0e8a74b42e97f08e381120a8b" }, { path = "docs/contracts/place.md", section = "4. Unmet pairs and uncovered records", sha256 = "25ebcd6189c36fa546cae8f0e8fbafac84389535e73ffb6efd1294295c47abbd" }, { path = "docs/contracts/place.md", section = "7. Open sets in shipped code", sha256 = "c3dd0066d7d637439264bb41301d3cd7b853bb0849a3810ddeb784d5d5fd6062" }]
checks = [{ command = "cargo test --locked -p pneuma-place", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }]

[[claim]]
id = "rule-04-02-removal"
says = "TypeRule removal passes."
artifacts = [{ path = "crates/pneuma-place/tests/contract.rs", sha256 = "d4aae37365f506a97dc523db91076af090a318db7f2ce0fb9dfa75dc983b3fe5" }, { path = "docs/contracts/place.md", section = "Ablation", sha256 = "692cd691abc811f8bc7a489ad10b8533faf2aae4bf7ff7e2bbf58ccd7fe929a9" }]
checks = [{ command = "cargo test --locked -p pneuma-place", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }]

[[claim]]
id = "rule-04-01-mutants"
says = "Zero unexplained mutants, CI is green, and question 21's default is recorded in docs/decisions.md."
artifacts = [{ path = "docs/contracts/place.md", section = "cargo-mutants", sha256 = "819c1b82b245c6c5abcf64c408ae8434ab9a44db3867a6b7c08286a7d559d90c" }, { path = "docs/decisions.md", sha256 = "4e22a100f33713408c11890fb6159118d49e15a756280e754b1d6269ebdbeb23" }]
checks = [{ command = "python3 -B tools/hand_mutants.py placement", by = "local" }, { command = "cargo mutants -p pneuma-place", by = "local" }]
captured = []
```
