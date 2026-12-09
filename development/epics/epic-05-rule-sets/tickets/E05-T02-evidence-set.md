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
