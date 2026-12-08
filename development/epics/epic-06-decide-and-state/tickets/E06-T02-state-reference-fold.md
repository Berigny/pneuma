# E06-T02 · F3.5a State reference fold and vectors

## Summary

**Role** engineer. **Target** `tools/ref/state.py`, `tools/make_state_vectors.py`, `spikes/vectors/state/` and the state crate contract, sections 1 to 10. **Depends on** [E05-T99](../../epic-05-rule-sets/tickets/E05-T99-finalise.md) and [E03-T99](../../epic-03-profile-and-grades/tickets/E03-T99-finalise.md); inside this plan it is a root task (`no-deps-state-reference-fold`).

## Tasks

1. Write the state crate contract, sections 1 to 10, with its readings.
2. Write the reference fold in standard-library Python with no floating point.
3. Write 25 or more scripted sessions and seeded random logs, and have the generator assert per-seq counts, grades, places, standing and due events before writing.
4. Record question 4's fold part in `docs/decisions.md`.

## Acceptance criteria

- [ ] RULE-06-03. The generator asserts per-seq counts, grades, places, standing and due events over 25 or more scripted sessions and seeded random logs before writing.
- [ ] RULE-06-01. `--check` passes, question 4's fold part is recorded in `docs/decisions.md`, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_state_vectors.py --check
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_state.py
```

## Notes

Step F3.5a in [foundation-steps.json](../../../../docs/foundation-steps.json). The [state crate contract](../../../../docs/contracts/state.md) gives the fold.

Handoffs are whole-epic: this step needs F3.3f ([E05-T06](../../epic-05-rule-sets/tickets/E05-T06-decay-and-six-sets.md)) and F2.1 ([E03-T01](../../epic-03-profile-and-grades/tickets/E03-T01-profile-contract.md)), but the plan waits for E03-T99 and E05-T99.

Question 4's fold part took its default here ([decisions](../../../../docs/decisions.md#defaults-taken), 2026-12-07; state.md reading 30).

## Result

Open. Committed at `3f03077`, `1fade8f`, `8c4deee` and `3367fac`. Pushed to main in the merge `7af4f68`; CI run 48001745889 passed 10 of 10 jobs there. The recheck of the state review's fixes (`024c855` to `c98010e`) and the F3 milestone review are pending.

state.md records the run of 2026-12-07: the generator writes the three files after every assertion, `--check` then matches, and the reference's unit tests pass. The vectors now hold 48 scripted sessions and 10 random logs; H37 to H45 were added at F3.5b, and H46 to H48 by the state review's fixes, through the generator's writer.
