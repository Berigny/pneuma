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

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:rules-loader-and-checker"
context = "epic-02"
goal = "pneuma-rules loads rule sets, refuses each lint with its code and hashes them canonically, free of evidence crates."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-02-04-lints"
says = "Every lint fixture fails with its code, inferred-only-counted among them."
artifacts = [{ path = "crates/pneuma-rules/src/check.rs", sha256 = "2b860c3ddc60a62365f248d0163e6726024a05be8cfe156bd441f9c358e7c18a" }, { path = "crates/pneuma-rules/tests/vectors.rs", sha256 = "39be162b9898f393937610b4a1e3fa40af43d2bcc9891a359aef0c50e3bb643d" }, { path = "docs/contracts/reason.md", section = "2. The checker", sha256 = "167ef80d37671855932732e38d0ab902db6e8280f52639f6508ac186b41f2223" }]
checks = [{ command = "cargo test --locked -p pneuma-rules --test vectors --test api", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-02-05-hash"
says = "The hash ignores TOML formatting and order and changes with any parameter."
artifacts = [{ path = "crates/pneuma-rules/src/hash.rs", sha256 = "5516d28db7d24b5d413df00fbcf199c8dafbcb1f6817ab4c4c495eb6d18f4b62" }, { path = "crates/pneuma-rules/tests/api.rs", sha256 = "4c2d1b66150628dbd442d52b1f55d53ff45ad7128bdb8073c027cdc4908ef0e5" }]
checks = [{ command = "cargo test --locked -p pneuma-rules --test vectors --test api", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-02-07-no-evidence-crates"
says = "pneuma-scan deps shows no evidence-* crate in the tree."
artifacts = [{ path = "crates/pneuma-rules/Cargo.toml", sha256 = "a1810e9fdd200f000ffe15f50e72884f2fe877253b2789ae554019011c8adfd0" }]
checks = [{ command = "cargo run --locked -p pneuma-scan -- deps", by = "local" }]
captured = [{ run = "47816222469", job = "purity" }]

[[claim]]
id = "rule-02-01-mutants"
says = "Zero unexplained mutants, and CI is green."
artifacts = [{ path = "docs/contracts/reason.md", section = "cargo-mutants", sha256 = "25021168a82d1941c887bdb2d21f539a971672c3dc5708c3903a7ce349adacc2" }]
checks = [{ command = "cargo mutants -p pneuma-rules", by = "local" }]
captured = []
```
