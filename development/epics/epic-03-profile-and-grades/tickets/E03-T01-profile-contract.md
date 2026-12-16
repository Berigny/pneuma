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

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:profile-contract"
context = "epic-03"
goal = "The profile contract's rules have vectors from the Python reference, whose ids equal CER's."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-03-02-generator"
says = "The generator asserts every profile rule, the idempotency key's layout and the four negative cases. --check passes."
artifacts = [{ path = "tools/make_profile_vectors.py", sha256 = "38452de73c5555144be5618d0babd3b9f46000f5ea9f38f7bb6739803fde2bb5" }, { path = "tools/ref/profile.py", sha256 = "b7f4338b47b02dbdeb7ee2bb5f3a216a01d300aa9bfefe1ebb4e75f7832de6ac" }, { path = "docs/contracts/profile.md", section = "9. The idempotency key", sha256 = "a90363199c81fa3b635d7904dba49faa85d365472428536303627afe5e20acf2" }]
checks = [{ command = "python3 -B tools/make_profile_vectors.py --check", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_profile.py", by = "local" }]
captured = [{ run = "47816222469", job = "vectors" }]

[[claim]]
id = "rule-03-04-cer-ids"
says = "Ids from Python equal CER's compute_id when run with --cer."
artifacts = [{ path = "docs/contracts/profile.md", section = "4. Sealing and ids", sha256 = "dd9f6dad81e424061d562eeefc90012b867c6b27cdd554b215eda6ec7e481a78" }]
checks = [{ command = "python3 -B tools/check_vectors.py --cer \"$CER\"", by = "local" }]
captured = []

[[claim]]
id = "rule-03-01-ci-green"
says = "CI is green, and question 2's default is recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", sha256 = "a6efc0a22361ffd7d0e0ed6467f35333f0f22f3bb8e40067fe5562469713670d" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "stable" }, { run = "47816222469", job = "macos" }, { run = "47816222469", job = "node" }, { run = "47816222469", job = "vectors" }, { run = "47816222469", job = "msrv" }, { run = "47816222469", job = "deny" }, { run = "47816222469", job = "purity" }, { run = "47816222469", job = "no-network" }, { run = "47816222469", job = "scan" }]
```
