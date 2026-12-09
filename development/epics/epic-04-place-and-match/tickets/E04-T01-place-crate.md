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
