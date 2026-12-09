# E05-T01 · F3.3a Python decide reference, shared fact builders and the place set

## Summary

**Role** engineer. **Target** `tools/ref/decide.py` with the shared fact builders, `tools/make_decide_vectors.py`, the final `rules/place.toml` and `spikes/vectors/decide/place.json`. **Depends on** [E02-T99](../../epic-02-rule-engine/tickets/E02-T99-finalise.md), [E03-T99](../../epic-03-profile-and-grades/tickets/E03-T99-finalise.md) and [E04-T99](../../epic-04-place-and-match/tickets/E04-T99-finalise.md); inside this plan it is a root task (`no-deps-decide-reference-and-place-set`).

## Tasks

1. Write sections 1 to 3 of the decide crate contract, the Python reference and the shared fact builders.
2. Finalise `rules/place.toml`, with `record_session` and the other-session overturn.
3. Write P1-P9, and run them through the Python engine and through `pneuma-rules` on fact fixtures.
4. Run removal and shuffle on the set.

## Acceptance criteria

- [ ] RULE-05-02. P1-P9 hold in Python and through pneuma-rules.
- [ ] RULE-05-02. Removal and shuffle pass on the set.
- [ ] RULE-05-01. `--check` passes and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_decide_vectors.py --check
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_decide.py
cargo test --locked -p pneuma-rules --test decide --test shipped
```

## Notes

Step F3.3a in [foundation-steps.json](../../../../docs/foundation-steps.json) and foundation [5.4](../../../../docs/foundation.md#54-pneuma-decide-named-cases). The [decide crate contract](../../../../docs/contracts/decide.md), sections 1 to 3, gives the builders and the place set.

Handoffs are whole-epic: this step needs F1.5, F2.4 and only F3.1 of Epic 04 ([E04-T01](../../epic-04-place-and-match/tickets/E04-T01-place-crate.md)), but the plan waits for E02-T99, E03-T99 and E04-T99.

## Result

Open. Committed at `73b4978`, `f85ee48` and `8f3fd4c`. Pushed to main in the merge `7af4f68`; CI run 48001745889 passed 10 of 10 jobs there. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md). Its fixes to this step add place cases where two conditions overturn one claim (`6be7d97`), send D28's near misses through the reference (`b1c44a5`) and check that the generator's order helpers move every list (`b5a9dc0`). They are committed on main but not yet pushed.

The review's fixes, `a1369a6` to `6efd922`, are recorded in the decide crate contract ([finding 02](../findings/02-review-fixes.md)). decide.md records the local checks: the 37 place cases F1.5 wrote by hand were rebuilt from batches through the builders and gave the same facts, held atoms and why-not queries, and five cases were added.
