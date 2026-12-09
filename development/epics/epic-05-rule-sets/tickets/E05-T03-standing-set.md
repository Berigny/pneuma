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
