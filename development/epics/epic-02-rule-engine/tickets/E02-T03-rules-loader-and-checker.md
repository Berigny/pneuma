# E02-T03 · F1.2 pneuma-rules: loader, checker, canonical hash and removal seam

## Summary

**Role** engineer. **Target** `crates/pneuma-rules`: `parse_toml`, `RuleSet`, `Param`, `Lint::ALL` with `check` and `check_without`, `compile`, `hash` and `RuleSet::without(PartId)`. **Depends on** [E02-T02](E02-T02-random-and-hash-vectors.md) and [E01-T99](../../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md).

## Tasks

1. Load rule sets from TOML with integer, decimal-string and enum-list parameters, and refuse a parameter given as a float.
2. Write the checker, `Lint::ALL`, with `check_without` for removal of each lint.
3. Hash the normalised canonical form with SHA-256, so formatting and order never move it.
4. Add the removal seam, `RuleSet::without(PartId)`.

## Acceptance criteria

- [ ] RULE-02-04. Every lint fixture fails with its code, inferred-only-counted among them.
- [ ] RULE-02-05. The hash ignores TOML formatting and order and changes with any parameter.
- [ ] RULE-02-07. `pneuma-scan deps` shows no `evidence-*` crate in the tree.
- [ ] RULE-02-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-rules --test vectors --test api
cargo run --locked -p pneuma-scan -- deps
cargo mutants -p pneuma-rules
```

## Notes

Step F1.2 in [foundation-steps.json](../../../../docs/foundation-steps.json). The [reason crate contract](../../../../docs/contracts/reason.md), sections 1, 2, 6 and 7, gives the loader, checker, hash and removal.

Risk 9 of [foundation 7.3](../../../../docs/foundation.md#73-risk-register), inferred facts reaching counted conclusions, retires at this step.

## Result

**Done** on 2026-12-06 and pushed.

- Commits `5498b98` to `446639c`.
- reason.md records cargo-mutants over the whole crate: 591 mutants, 533 caught, 58 unviable, none missed, after a first run whose 81 survivors and 16 timeouts were killed or made to end.
- CI on GitHub Actions: run 47816222469 at `7da99aa` on origin/main, which holds F1, passed 10 of 10 jobs.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).
