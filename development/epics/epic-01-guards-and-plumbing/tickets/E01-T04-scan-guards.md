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
