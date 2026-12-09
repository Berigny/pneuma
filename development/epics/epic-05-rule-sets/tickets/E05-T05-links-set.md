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
