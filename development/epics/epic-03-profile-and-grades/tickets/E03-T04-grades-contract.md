# E03-T04 · F2.4 Grades contract, Python reference and vectors

## Summary

**Role** engineer. **Target** `docs/contracts/grades.md`, `tools/ref/grades.py`, `tools/make_grades_vectors.py` and `spikes/vectors/grades/`. **Depends on** [E01-T99](../../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md); inside this plan it is a root task (`no-deps-grades-contract`).

## Tasks

1. Write the grades crate contract: bands, the exact product, display, score, grade, tiers, windows, demotion, the cap, readings 1 to 8, item kinds and the comparison with DSS's truth table.
2. Write the Python reference and the generator, which asserts 37/19/7/1 grades over 64 triples, 11 products, the 24 scores and design 5's worked example before it writes.
3. Compare once with DSS's 64-state truth table, and record its missing Disputed rows and the DSS case not imported.

## Acceptance criteria

- [ ] RULE-03-02 and RULE-03-06. The generator asserts 37/19/7/1, 11 products and 24 scores. `--check` passes.
- [ ] RULE-03-06. The spec records the comparison with DSS's truth table, its missing Disputed rows and the DSS case not imported.
- [ ] RULE-03-01. CI is green, and the readings the grades crate contract relies on are recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_grades_vectors.py --check
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_grades.py
```

## Notes

Step F2.4 in [foundation-steps.json](../../../../docs/foundation-steps.json) and foundation [5.3](../../../../docs/foundation.md#53-pneuma-grade). The [grades crate contract](../../../../docs/contracts/grades.md#8-the-comparison-with-dsss-truth-table), section 8, holds the DSS comparison.

Question 5's other six readings were taken here ([decisions](../../../../docs/decisions.md#defaults-taken), 2026-12-07).

## Result

**Done** on 2026-12-07 and pushed.

- Commits `d160b21` to `33b54c8`, with `33b54c8` for question 5's other readings.
- grades.md records the checks: the generator writes 314 cases in six files; `test_grades.py` checks that each contract check fails on a planted mistake; DSS's truth table was compared once, as section 8 records.
- CI on GitHub Actions: run 47816222469 at `7da99aa` on origin/main, which holds F2, passed 10 of 10 jobs.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).
