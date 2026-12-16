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

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:grades-contract"
context = "epic-03"
goal = "The grades contract has vectors from the Python reference, compared once with DSS's truth table."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-03-02-generator"
says = "The generator asserts 37/19/7/1, 11 products and 24 scores. --check passes."
artifacts = [{ path = "tools/make_grades_vectors.py", sha256 = "cf0d5be99beb4b48a03ef725970f1260eae5c7f9da638d5a78d5e988c4ccb6b0" }, { path = "tools/ref/grades.py", sha256 = "04f5c3b70df80f1cb49f6c5e4e918346bb3471e55bb474b6f1c43db7cb290765" }]
checks = [{ command = "python3 -B tools/make_grades_vectors.py --check", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_grades.py", by = "local" }]
captured = [{ run = "47816222469", job = "vectors" }]

[[claim]]
id = "rule-03-06-dss"
says = "The spec records the comparison with DSS's truth table, its missing Disputed rows and the DSS case not imported."
artifacts = [{ path = "docs/contracts/grades.md", section = "8. The comparison with DSS's truth table", sha256 = "34ee96ce1214ac5e3240ed9f9f2dfa2bf1f4e1e15bb771e050353dc7465e5c83" }]
captured = []

[[claim]]
id = "rule-03-01-ci-green"
says = "CI is green, and the readings the grades crate contract relies on are recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", sha256 = "a6efc0a22361ffd7d0e0ed6467f35333f0f22f3bb8e40067fe5562469713670d" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "stable" }, { run = "47816222469", job = "macos" }, { run = "47816222469", job = "node" }, { run = "47816222469", job = "vectors" }, { run = "47816222469", job = "msrv" }, { run = "47816222469", job = "deny" }, { run = "47816222469", job = "purity" }, { run = "47816222469", job = "no-network" }, { run = "47816222469", job = "scan" }]
```
