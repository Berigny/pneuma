# E02-T02 · F1.1b Random and hash vectors for the rule engine

## Summary

**Role** engineer. **Target** `spikes/vectors/reason/random.json` and `hash.json`, written by `tools/make_reason_vectors.py`. **Depends on** [E02-T01](E02-T01-reason-contract.md).

## Tasks

1. Write 2,000 seeded small rule sets (up to 6 predicates, 8 rules, 3 overturn conditions, acyclic outranking, 10 facts) with their held atoms, undecided records and traces.
2. Write the hash cases: shuffled TOML and parameter changes, in all three parameter forms.
3. Compare two generator runs, in two processes, byte for byte.

## Acceptance criteria

- [ ] RULE-02-03. 2,000 seeded random cases written, identical across two runs.
- [ ] RULE-02-05. One hash for shuffled TOML and another for any parameter change.
- [ ] RULE-02-01. `--check` passes and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_reason_vectors.py --check
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_reason.py
```

## Notes

Step F1.1b in [foundation-steps.json](../../../../docs/foundation-steps.json). The [reason crate contract](../../../../docs/contracts/reason.md), "Random sets" and "The hash", holds R1 and H1-H14.

## Result

**Done** on 2026-12-06 and pushed.

- Commits `831ed6b` to `b7d0386`.
- reason.md records that `test_reason.py` runs the generator twice, in two processes with other `PYTHONHASHSEED` values, and compares every file byte for byte with the other run and with the committed file. `random.json` is about 15 MB.
- CI on GitHub Actions: run 47816222469 at `7da99aa` on origin/main, which holds F1, passed 10 of 10 jobs.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).
