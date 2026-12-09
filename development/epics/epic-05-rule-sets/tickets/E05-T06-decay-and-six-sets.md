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
