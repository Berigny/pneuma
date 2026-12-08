# E02-T01 · F1.1a Reason contract, Python reference engine, conformance and lint vectors

## Summary

**Role** engineer. **Target** `docs/contracts/reason.md`, `tools/ref/reason.py`, `tools/make_reason_vectors.py` and `spikes/vectors/reason/{conformance,lints}.json`. **Depends on** [E01-T99](../../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md); inside this plan it is a root task (`no-deps-reason-contract`).

## Tasks

1. Write the reason crate contract: the format with integer, decimal-string and enum-list parameters, stages, outranking, undecided, errors, why and why-not, the hash, the lints, readings, and case tables for X1-X22 and every lint.
2. Write the reference engine in `tools/ref/reason.py`, reading TOML with `tomllib`.
3. Write the generator, which asserts X1-X22 and every lint before it writes, and its manifest line.

## Acceptance criteria

- [ ] RULE-02-02. The generator asserts X1-X22 and every lint before writing. The manifest names the generator.
- [ ] RULE-02-02. `--check` passes, and fails when an X case or a lint in the reason crate contract has no vector.
- [ ] RULE-02-01. CI is green, and question 6's default is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_reason_vectors.py --check
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_reason.py
python3 -B tools/check_vectors.py
```

## Notes

Step F1.1a in [foundation-steps.json](../../../../docs/foundation-steps.json) and foundation [5.2](../../../../docs/foundation.md#52-pneuma-rules). The [reason crate contract](../../../../docs/contracts/reason.md) holds the cases.

Question 6, the rule-engine semantics, took its default here ([decisions](../../../../docs/decisions.md#defaults-taken-1), 2026-12-06).

## Result

**Done** on 2026-12-06 and pushed.

- Commits `3811b86` to `e446a83`, with `93627f0` for question 6's default.
- reason.md records the checks: the generator asserts every case's claims and the shuffle and reversal of every list; `test_reason.py` checks that `--check` fails when an X or L case has no vector or a lint is renamed.
- CI on GitHub Actions: run 47816222469 at `7da99aa` on origin/main, which holds F1, passed 10 of 10 jobs.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).
