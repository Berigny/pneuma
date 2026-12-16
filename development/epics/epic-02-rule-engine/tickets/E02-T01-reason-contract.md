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

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:reason-contract"
context = "epic-02"
goal = "The reason contract's cases and lints have vectors from the Python reference, checked before they are written."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-02-02-generator"
says = "The generator asserts X1-X22 and every lint before writing. The manifest names the generator."
artifacts = [{ path = "tools/make_reason_vectors.py", sha256 = "8bedd10e7019062a1533c2e78454a08911d1d26e0db7d78d0f5b8e32d7fb438e" }, { path = "tools/vectors.toml", sha256 = "f133564f731906e3beb276ad4c59ccd967dffc77b3ddb815d5cd6fb81771611b" }, { path = "docs/contracts/reason.md", section = "8. Vectors", sha256 = "033b10883f0baf6c66007e255e71146fb623a9fbb6e0b7eac37340bc4c8a1bf0" }]
checks = [{ command = "python3 -B tools/make_reason_vectors.py --check", by = "local" }]
captured = [{ run = "47816222469", job = "vectors" }]

[[claim]]
id = "rule-02-02-check"
says = "--check passes, and fails when an X case or a lint in the reason crate contract has no vector."
artifacts = [{ path = "tools/ref/tests/test_reason.py", sha256 = "53127dbb12f427f22ffc739432a6780b897246166b40a6902190c478a22f08a7" }]
checks = [{ command = "python3 -B tools/make_reason_vectors.py --check", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_reason.py", by = "local" }, { command = "python3 -B tools/check_vectors.py", by = "local" }]
captured = [{ run = "47816222469", job = "vectors" }]

[[claim]]
id = "rule-02-01-ci-green"
says = "CI is green, and question 6's default is recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", sha256 = "a6efc0a22361ffd7d0e0ed6467f35333f0f22f3bb8e40067fe5562469713670d" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "stable" }, { run = "47816222469", job = "macos" }, { run = "47816222469", job = "node" }, { run = "47816222469", job = "vectors" }, { run = "47816222469", job = "msrv" }, { run = "47816222469", job = "deny" }, { run = "47816222469", job = "purity" }, { run = "47816222469", job = "no-network" }, { run = "47816222469", job = "scan" }]
```
