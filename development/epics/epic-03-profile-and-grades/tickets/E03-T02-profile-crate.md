# E03-T02 · F2.2 pneuma-profile crate

## Summary

**Role** engineer. **Target** `crates/pneuma-profile`: `Kind::ALL`, `Record`, `Actor`, `Content`, `to_object`, `seal`, `check_profile` and `check_profile_without`, `deterministic_at`, `idem_key`, `period_of`, `day_of`, the fact log and `RunStamp`. **Depends on** [E03-T01](E03-T01-profile-contract.md) and [E01-T99](../../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md).

## Tasks

1. Write the crate from the profile crate contract, with `ProfileRule::ALL` and its removal seam.
2. Keep `deterministic_at` for events only: a capture's salt is never derived.
3. Read every vector, and add the properties: typed to bytes to `check_profile` is the identity, any field change changes the id, and decimal fields refuse leading zeros, signs and JSON numbers.

## Acceptance criteria

- [ ] RULE-03-03. Every vector's bytes and id match. Every bad case gives its code, a boolean count, a JSON-number code and a field of the wrong type included. '10' stays a string.
- [ ] RULE-03-07. ProfileRule removal passes. The properties hold.
- [ ] RULE-03-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-profile --test vectors --test props --test api
cargo mutants -p pneuma-profile
```

## Notes

Step F2.2 in [foundation-steps.json](../../../../docs/foundation-steps.json). The [profile crate contract](../../../../docs/contracts/profile.md), sections 1 to 11, gives the crate.

## Result

**Done** on 2026-12-07 and pushed.

- Commits `fbd8138` to `128e4f8`.
- profile.md records cargo-mutants over `pneuma-profile`: 293 mutants, 250 caught, 43 unviable, none missed. `tests/props.rs` redraws fields of the 45 records and checks the identity and the id change.
- CI on GitHub Actions: run 47816222469 at `7da99aa` on origin/main, which holds F2, passed 10 of 10 jobs.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:profile-crate"
context = "epic-03"
goal = "pneuma-profile reads every profile vector to the byte and refuses every bad case with its code."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-03-03-vectors"
says = "Every vector's bytes and id match. Every bad case gives its code, a boolean count, a JSON-number code and a field of the wrong type included. '10' stays a string."
artifacts = [{ path = "crates/pneuma-profile/tests/vectors.rs", sha256 = "b22ae7c0afc1ee0a556d4d219c65cb2ca741c8d0c5415f91a09bc76debebc69c" }, { path = "crates/pneuma-profile/tests/api.rs", sha256 = "82f9c909bf53b27affd02829a802f4fc8125c15d36be6af99df0421c3a25fe1c" }]
checks = [{ command = "cargo test --locked -p pneuma-profile --test vectors --test props --test api", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-03-07-removal-and-properties"
says = "ProfileRule removal passes. The properties hold."
artifacts = [{ path = "crates/pneuma-profile/tests/props.rs", sha256 = "2fe524f0dd0b70f1fd47f01e401640d24a9993b91ed3ca8aab64d76b26e81eb0" }]
checks = [{ command = "cargo test --locked -p pneuma-profile --test vectors --test props --test api", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-03-01-mutants"
says = "Zero unexplained mutants, and CI is green."
artifacts = [{ path = "docs/contracts/profile.md", section = "cargo-mutants", sha256 = "a4819fd229a514d681b1f8b496c3e153dfab03f130070374a8fe49133d865b2d" }]
checks = [{ command = "cargo mutants -p pneuma-profile", by = "local" }]
captured = []
```
