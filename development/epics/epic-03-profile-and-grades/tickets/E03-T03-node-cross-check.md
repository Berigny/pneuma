# E03-T03 · F2.3 Node cross-check of profile ids and event times

## Summary

**Role** engineer. **Target** `tests/js/profile.mjs`, the `node` job and `crates/pneuma-profile/tests/node.rs`. **Depends on** [E03-T02](E03-T02-profile-crate.md).

## Tasks

1. Import CER's `tools/reference/evidence.mjs` (`objectId`, `seal`) and `log.mjs` (`serviceAt`, `formatMillis`) from a CER checkout at the pinned commit.
2. Check CER out read-only into a temporary folder in the `node` job.
3. Run every profile vector through Node, and every `at` vector through `serviceAt` and `formatMillis`.
4. Locate CER from Rust through `cargo metadata`, as the lattice dictionaries test does.

## Acceptance criteria

- [ ] RULE-03-04. Every id and `at` agree in Python, Rust and Node.
- [ ] RULE-03-04. The job asserts the pinned commit.
- [ ] RULE-03-01. CI is green.

## Verification

From the repository root, at the revision under check:

```sh
node tests/js/profile.mjs --pin
CER=/path/to/cer   # a read-only checkout at the commit printed above
node tests/js/profile.mjs --cer "$CER"
cargo test --locked -p pneuma-profile --test node
cargo test --locked --release -p pneuma-profile --test node
```

## Notes

Step F2.3 in [foundation-steps.json](../../../../docs/foundation-steps.json). The [profile crate contract](../../../../docs/contracts/profile.md#12-the-node-cross-check), section 12, and the [CI contract](../../../../docs/contracts/ci.md#11-cer-a-private-repository), section 11, give the check and the fetch.

The node job reads CER and never writes to it. CER stays a pinned dependency.

## Result

**Done** on 2026-12-07 and pushed.

- Commits `d967605` to `b7572d9`, and the node job's fetch of CER's private repository: `b341da9`, `f977b41` and `ecf2d11` (merged in `68fabab`), `1728c75` and `56ac577`. The range `b341da9` to `56ac577` also holds unrelated F2 commits.
- profile.md records `node tests/js/profile.mjs --cer` with Node 22: 45 objects, 22 schema hashes, 74 refused objects, 11 `at` values, 14 times, 25 lanes and 19 keys agree; `tests/node.rs` passed T18 to T20 in debug and release.
- CI on GitHub Actions: run 47816222469 at `7da99aa` on origin/main, which holds F2, passed 10 of 10 jobs. It includes the `node` job.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).
