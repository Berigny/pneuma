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

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:node-cross-check"
context = "epic-03"
goal = "Python, Rust and CER's JavaScript agree on every profile id and at."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-03-04-agree"
says = "Every id and at agree in Python, Rust and Node."
artifacts = [{ path = "tests/js/profile.mjs", sha256 = "6ffa30541b2bd825d4430598bfcb16657b8588e897d82a80909f3b0bb77c719b" }, { path = "crates/pneuma-profile/tests/node.rs", sha256 = "a6434b8eb8cb4bd2964435115d258b430ef68aac311491de2f1e87307d439fbf" }, { path = "docs/contracts/profile.md", section = "12. The Node cross-check", sha256 = "5171f1969a0c5f7764b5a8b5a9016beae47361c5e37dd8d4e01ecd53c48d631b" }]
checks = [{ command = "node tests/js/profile.mjs --pin", by = "local" }, { command = "node tests/js/profile.mjs --cer \"$CER\"", by = "local" }, { command = "cargo test --locked -p pneuma-profile --test node", by = "local" }, { command = "cargo test --locked --release -p pneuma-profile --test node", by = "local" }]
captured = [{ run = "47816222469", job = "node" }, { run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-03-04-pinned-commit"
says = "The job asserts the pinned commit."
artifacts = [{ path = ".github/workflows/ci.yml", sha256 = "cdc3e8e06aef4ca08635225e040f75e9631f17383309baea6342cc95431fe147" }, { path = "tests/js/profile.mjs", sha256 = "6ffa30541b2bd825d4430598bfcb16657b8588e897d82a80909f3b0bb77c719b" }]
checks = [{ command = "node tests/js/profile.mjs --pin", by = "local" }, { command = "node tests/js/profile.mjs --cer \"$CER\"", by = "local" }]
captured = [{ run = "47816222469", job = "node" }]

[[claim]]
id = "rule-03-01-ci-green"
says = "CI is green."
artifacts = [{ path = ".github/workflows/ci.yml", sha256 = "cdc3e8e06aef4ca08635225e040f75e9631f17383309baea6342cc95431fe147" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "stable" }, { run = "47816222469", job = "macos" }, { run = "47816222469", job = "node" }, { run = "47816222469", job = "vectors" }, { run = "47816222469", job = "msrv" }, { run = "47816222469", job = "deny" }, { run = "47816222469", job = "purity" }, { run = "47816222469", job = "no-network" }, { run = "47816222469", job = "scan" }]
```
