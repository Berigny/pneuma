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
