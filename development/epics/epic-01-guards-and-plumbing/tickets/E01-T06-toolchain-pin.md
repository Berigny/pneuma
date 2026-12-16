# E01-T06 · F0.6 Toolchain pin, stable early-warning job and macos job

## Summary

**Role** engineer. **Target** `rust-toolchain.toml`, `tools/toolchain.py`, and the `rust`, `stable` and `macos` jobs of `.github/workflows/ci.yml`. **Depends on** [E01-T01](E01-T01-workspace-manifest.md).

## Tasks

1. Pin an exact stable release in `rust-toolchain.toml`, and record its `char::UNICODE_VERSION` beside the pin.
2. Make the `rust`, `vectors`, `no-network` and later `scale` jobs install the pin, print `rustc -V` and run `tools/toolchain.py check` before anything else.
3. Add a `stable` job that runs the `rust` job's steps on the newest release and cannot fail the workflow.
4. Add a `macos` job on `macos-latest` that runs `cargo check --workspace --all-targets --locked` and the spike's tests.

## Acceptance criteria

- [ ] RULE-01-08. The pinned jobs report the pinned rustc, 1.100.1, with Unicode 18.0.0.
- [ ] RULE-01-08. stable runs and cannot block a merge.
- [ ] RULE-01-08. macos checks the workspace and runs the spike's tests on macos-latest.
- [ ] RULE-01-01. CI is green.

## Verification

From the repository root, at the revision under check:

```sh
rustup toolchain install --no-self-update
rustc -V
python3 -B tools/toolchain.py check
python3 -B tools/toolchain.py jobs
python3 -B -m unittest discover -s tools/tests -t tools -p test_toolchain.py
cargo check --workspace --all-targets --locked
cargo test --locked -p pneuma-lattice -p pneuma-walks -p pneuma-codes -p pneuma-depth
```

The last two are the `macos` job's commands, which also run on the owner's Mac. A manual run with `stable_fails` set shows that a failing `stable` job leaves the run passing.

## Notes

Step F0.6 in [foundation-steps.json](../../../../docs/foundation-steps.json). The [CI contract](../../../../docs/contracts/ci.md), sections 6 to 10, gives the pin, the check and the jobs' rules.

Risk 6 of [foundation 7.3](../../../../docs/foundation.md#73-risk-register), hidden nondeterminism, is held by this pin from F0.6 on. [AGENTS.md](../../../../AGENTS.md) says a new release is a commit of its own.

## Result

**Done** on 2026-12-06 and pushed.

- Commits `1cf5797`, `f1d62ee` and `fb6d0dd`.
- ci.md records the local checks: the probe printed 18.0.0 with 1.100.1 and 16.0.0 with 1.89.0, and `toolchain.py check` failed with `RUSTUP_TOOLCHAIN=1.89.0`, naming both values.
- On GitHub Actions, run 47652809240 at `09fab93`: the `rust`, `no-network` and `macos` jobs printed rustc 1.100.1 and Unicode 18.0.0 on `ubuntu-latest` and `macos-latest`. Run 47653169088, with `stable_fails` set, failed the `stable` job and passed the run. Run 47816222469 at `7da99aa` passed 10 of 10 jobs.
- The F0 review added J34, J36 and J45 for `RUSTUP_TOOLCHAIN` in a step's commands and the guards' required steps.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:toolchain-pin"
context = "epic-01"
goal = "The pinned jobs run the exact Rust release and Unicode version, stable warns without blocking, and macos runs the spike's tests."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-01-08-pinned-rustc"
says = "The pinned jobs report the pinned rustc, 1.100.1, with Unicode 18.0.0."
artifacts = [{ path = "rust-toolchain.toml", sha256 = "30f620bf8acb906417a0ab713ed5ff94c509ee075aef720cca10bd98f5c5b5fc" }, { path = "tools/toolchain.py", sha256 = "a15763b290f1c913500964a713865de066fe3e5c0a360042aad50d783f8771ab" }]
checks = [{ command = "rustup toolchain install --no-self-update", by = "local" }, { command = "rustc -V", by = "local" }, { command = "python3 -B tools/toolchain.py check", by = "local" }, { command = "python3 -B tools/toolchain.py jobs", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "macos" }, { run = "47816222469", job = "no-network" }]

[[claim]]
id = "rule-01-08-stable"
says = "stable runs and cannot block a merge."
artifacts = [{ path = "docs/contracts/ci.md", section = "8. The stable job", sha256 = "01d40c6aeab843ce502223d9d4be3f515d9c3f1e410ff959b5a46c3bdd7da685" }]
checks = [{ command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_toolchain.py", by = "local" }]
captured = [{ run = "47816222469", job = "stable" }, { run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-01-08-macos"
says = "macos checks the workspace and runs the spike's tests on macos-latest."
artifacts = [{ path = "docs/contracts/ci.md", section = "9. The macos job", sha256 = "51e0bf11677ffa6cae8e46bcb2e126f95345c6d92b943fa4b6dc2716f0e82e6f" }]
checks = [{ command = "cargo check --workspace --all-targets --locked", by = "local" }, { command = "cargo test --locked -p pneuma-lattice -p pneuma-walks -p pneuma-codes -p pneuma-depth", by = "local" }]
captured = [{ run = "47816222469", job = "macos" }]

[[claim]]
id = "rule-01-01-ci-green"
says = "CI is green."
artifacts = [{ path = ".github/workflows/ci.yml", sha256 = "cdc3e8e06aef4ca08635225e040f75e9631f17383309baea6342cc95431fe147" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "stable" }, { run = "47816222469", job = "macos" }, { run = "47816222469", job = "node" }, { run = "47816222469", job = "vectors" }, { run = "47816222469", job = "msrv" }, { run = "47816222469", job = "deny" }, { run = "47816222469", job = "purity" }, { run = "47816222469", job = "no-network" }, { run = "47816222469", job = "scan" }]
```
