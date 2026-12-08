# E01-T02 · F0.2 Vector layout, Python reference base, case-id coverage and contract template

## Summary

**Role** engineer. **Target** `tools/ref/` (canonical writer, envelope checker and case-id coverage), `tools/vectors.toml`, the `vectors` job and `docs/contracts/TEMPLATE.md`. **Depends on** [E01-T01](E01-T01-workspace-manifest.md).

## Tasks

1. Lift the spike's canonical writer into `tools/ref/`, and add the envelope checker and the case-id coverage checker, which reads the case table of each crate contract.
2. Write `tools/vectors.toml`, one generator per folder under `spikes/vectors/`, and narrow the spike generator's `--check` to its own top-level files and `dictionaries/`.
3. Make the `vectors` job loop over the manifest through `tools/check_vectors.py`, so a folder no generator claims fails it.
4. Write `docs/contracts/TEMPLATE.md`, with conformance, ablation and mutants sections and a case table, beside the shared rules in `docs/contracts/README.md`.

## Acceptance criteria

- [ ] RULE-01-04. The spike's `--check` passes and ignores `spikes/vectors/<other>/`. A folder no generator claims fails the vectors job.
- [ ] RULE-01-04. The envelope checker refuses a case with both expect and error, duplicate names, a JSON number for a code, and non-ASCII text outside `utf8_hex`.
- [ ] RULE-01-04. A case id in a contract table with no vector fails `--check`.
- [ ] RULE-01-01. CI is green, and the defaults of questions 12 and 13 are recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B -m unittest discover -s tools/ref/tests -t tools
python3 -B tools/check_vectors.py --claims-only
python3 -B tools/check_vectors.py
python3 -B tools/make_codes_walks_vectors.py --check
```

Step F0.2's tests: the canonical writer byte-equal to the spike writer on every spike file, good and bad envelopes, a self-test with a stray folder and a contract fixture naming a case id with no vector.

## Notes

Step F0.2 in [foundation-steps.json](../../../../docs/foundation-steps.json) and foundation [2.2](../../../../docs/foundation.md#22-vectors-and-reference-generators). The shared rules for crate contracts and vectors are in [docs/contracts/README.md](../../../../docs/contracts/README.md), with the [template](../../../../docs/contracts/TEMPLATE.md).

Questions 12 and 13 took their defaults here ([decisions](../../../../docs/decisions.md#defaults-taken-1), 2026-12-06). Risk 10 of [foundation 7.3](../../../../docs/foundation.md#73-risk-register), vectors and CI drift, retires at this step.

## Result

**Done** on 2026-12-06 and pushed.

- Commits `24a39ab` to `e778390`.
- The F0 review's fixes made coordinates and generations decimal members in vector files (`cac6ef6`), made the spike's `--check` own every file it answers for (`0a3ce5f`) and added boundary cases for the reference package (`315769d`).
- CI on GitHub Actions: run 47652809240 at `09fab93` passed all ten jobs, and run 47816222469 at `7da99aa`, on origin/main, passed 10 of 10. Both include the `vectors` job.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).
