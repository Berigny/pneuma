# E01-T04 · F0.4 pneuma-scan: dependency, purity, word-to-prime and delete guards

## Summary

**Role** engineer. **Target** `pneuma-scan`'s `deps`, `purity`, `primes` and `deletes` subcommands, and the `purity` job. **Depends on** [E01-T03](E01-T03-leak-scan.md).

## Tasks

1. `deps` over `cargo metadata`: no `evidence-*` crate under `pneuma-rules`, no path from a deciding crate to `pneuma-similar`, `pneuma-synth` a leaf, and no tokio, rmcp, reqwest, hyper or direct rusqlite, except `pneuma-synth`'s dev-dependency on rusqlite at CER's `=0.43` with `bundled`.
2. `purity`: `cargo tree -e normal` checks after CER's, and a source check for `std::fs`, `std::net`, `std::process`, `std::thread`, `SystemTime`, `Instant` and `UNIX_EPOCH` in pure crates.
3. `primes`: a JSON, TOML or CSV file outside `crates/pneuma-lattice` that maps a word to a lattice prime fails.
4. `deletes`: a removal call outside tests, the vault's erasure module and its orphan sweep fails unless its line carries `DELETE-OK(<reason>)`.
5. Plant each fault in a fixture, and add the `purity` job on every push and pull request.

## Acceptance criteria

- [ ] RULE-01-02 and RULE-01-06. All guards pass on the repository and each planted fixture fails with its finding.
- [ ] RULE-01-06. The purity job runs on every push and PR.
- [ ] RULE-01-01. Zero unexplained mutants in `pneuma-scan`, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo run --locked -p pneuma-scan -- deps
cargo run --locked -p pneuma-scan -- purity
cargo run --locked -p pneuma-scan -- primes
cargo run --locked -p pneuma-scan -- deletes
cargo test --locked -p pneuma-scan --test deps --test purity --test primes --test deletes
```

## Notes

Step F0.4 in [foundation-steps.json](../../../../docs/foundation-steps.json) and foundation [3.2](../../../../docs/foundation.md#32-dependencies-and-guards). The [scan crate contract](../../../../docs/contracts/scan.md), sections 9 to 12, gives the checks; cases S33 to S57 hold the fixtures.

## Result

**Done** on 2026-12-06 and pushed.

- Commits `c01ad3d`, `bb06c0d` and `a6a1ad7`.
- scan.md records F0.4's cargo-mutants runs: 512 mutants over the files it adds or changes, 43 missed; reruns over `data.rs` and `deletes.rs` (193, 1 missed) and three functions (66, none missed). scan.md explains each survivor.
- CI on GitHub Actions: run 47652809240 at `09fab93` passed all ten jobs, and run 47816222469 at `7da99aa`, on origin/main, passed 10 of 10. Both include the `purity` and `scan` jobs.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:scan-guards"
context = "epic-01"
goal = "The dependency, purity, word-to-prime and removal guards pass on the repository and fail on each planted fixture."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-01-02-guards"
says = "All guards pass on the repository and each planted fixture fails with its finding."
artifacts = [{ path = "crates/pneuma-scan/tests/deps.rs", sha256 = "248976aaf17fdacf8d6936094fdb5261cffd85ae0324540e257989a146f76635" }, { path = "crates/pneuma-scan/tests/purity.rs", sha256 = "6a53a5ddc1a444a3c1f97980e754b0e6563720387887398de5c5d983bc802bf5" }, { path = "crates/pneuma-scan/tests/primes.rs", sha256 = "b0973f919d65971238312ff859408a5da9ec19d2b063a2cca1bcca0f0a7f2f86" }, { path = "crates/pneuma-scan/tests/deletes.rs", sha256 = "691c3a3b0e22cfe4fd870541dcceff0e00af61c0a5d9c708241a09b1b468f9e7" }]
checks = [{ command = "cargo run --locked -p pneuma-scan -- deps", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- purity", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- primes", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- deletes", by = "local" }, { command = "cargo test --locked -p pneuma-scan --test deps --test purity --test primes --test deletes", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "purity" }, { run = "47816222469", job = "scan" }]

[[claim]]
id = "rule-01-06-purity-job"
says = "The purity job runs on every push and PR."
artifacts = [{ path = ".github/workflows/ci.yml", sha256 = "cdc3e8e06aef4ca08635225e040f75e9631f17383309baea6342cc95431fe147" }, { path = "docs/contracts/scan.md", section = "10. The purity check", sha256 = "ad53bbe63fb63cecd261f43825da52ccc34220727275e57b4171e5a8313c3ab2" }]
captured = [{ run = "47816222469", job = "purity" }]

[[claim]]
id = "rule-01-01-mutants"
says = "Zero unexplained mutants in pneuma-scan, and CI is green."
artifacts = [{ path = "docs/contracts/scan.md", section = "cargo-mutants", sha256 = "3d297fbde9c54f6b3b8c4eb114a87d22359fc95ce6dccc73315f39c6f349c08a" }]
captured = []
```
