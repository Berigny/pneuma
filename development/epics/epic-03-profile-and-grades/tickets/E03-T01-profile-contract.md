# E03-T01 · F2.1 Profile contract, schemas, Python reference and vectors

## Summary

**Role** engineer. **Target** `docs/contracts/profile.md`, `schemas/pneuma/<kind>@1.json`, `tools/ref/profile.py`, `tools/make_profile_vectors.py` and `spikes/vectors/profile/`. **Depends on** [E01-T99](../../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md); inside this plan it is a root task (`no-deps-profile-contract`).

## Tasks

1. Write the profile crate contract: the object shape, content, profile data, the 22 kinds, the negative-type rules, empty values, the run stamp, the deterministic `at` for events only, the random salt of captures, the idempotency key with its delivery part, file format ids, periods and the fact log.
2. Write one schema file per kind, and the Python reference.
3. Write the generator, which asserts every profile rule, the key's layout and the four negative cases before it writes, and the six vector files.
4. Recompute ids with a CER checkout through `--cer`.

## Acceptance criteria

- [ ] RULE-03-02. The generator asserts every profile rule, the idempotency key's layout and the four negative cases. `--check` passes.
- [ ] RULE-03-04. Ids from Python equal CER's compute_id when run with `--cer`.
- [ ] RULE-03-01. CI is green, and question 2's default is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_profile_vectors.py --check
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_profile.py
CER=/path/to/cer   # a read-only checkout at 015d60cd31265d56bf155ece4e653e0afcad8ed5
python3 -B tools/check_vectors.py --cer "$CER"
```

## Notes

Step F2.1 in [foundation-steps.json](../../../../docs/foundation-steps.json). The [profile crate contract](../../../../docs/contracts/profile.md) holds the cases; the schemas are under `schemas/pneuma/`.

Question 2, record kinds and field names, took its default here ([decisions](../../../../docs/decisions.md#defaults-taken), 2026-12-07). It freezes at gate D.

## Result

**Done** on 2026-12-07 and pushed.

- Commits `75b95aa` to `04f24ce`; the last records question 2's default.
- profile.md records the checks: the generator writes 189 cases; with `--cer`, CER's `evidence id` equals Python's id for all 45 objects, and `evidence file-hash` equals Python's hash for all 22 schema files.
- CI on GitHub Actions: run 47816222469 at `7da99aa` on origin/main, which holds F2, passed 10 of 10 jobs.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).
