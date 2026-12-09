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
