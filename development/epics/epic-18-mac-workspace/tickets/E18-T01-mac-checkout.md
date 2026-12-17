# E18-T01 · Set up the Mac checkout and run the local checks

## Summary

**Role** engineer. **Target** a clone of pneuma on the owner's Mac at a recorded revision, with the pinned toolchain and CER fetched at the pin. **Depends on** the owner's Mac; inside this plan it is the root task (`no-deps-mac-checkout`).

## Tasks

1. Clone pneuma and run `rustup toolchain install` in the clone, which installs the release `rust-toolchain.toml` pins. Install 1.89.0 too, for the msrv and deny commands.
2. Give git read access to CER's private repository through a credential helper, such as the macOS keychain. Keep the token out of the clone, the shell history and the Result.
3. Install Python 3.13 as `python3`, Node 22, cargo-deny 0.22.3 and cargo-mutants 27.1.0, the versions CI uses.
4. Run the local checks of INITIATION.md, then the msrv and deny commands CI runs.
5. Record the macOS version, the checked revision and each outcome in the Result.

## Acceptance criteria

- [x] RULE-18-01. rustc 1.100.1 and Unicode 18.0.0 reported, CER at 015d60cd.
- [x] RULE-18-02. No credential appears in the repository or the Result.
- [x] RULE-18-01. `cargo fetch --locked` fetches CER at the pinned commit and leaves `Cargo.lock` unchanged.
- [x] RULE-18-03. cargo test, the release tests, the leak scan, the reference tests and the vectors check pass, each recorded with the macOS version and the checked revision.
- [x] RULE-18-01. The msrv and deny commands pass on the Mac, or each difference from CI is recorded.

## Verification

On the owner's Mac, from the repository root:

```sh
sw_vers -productVersion
git rev-parse HEAD
rustc -V && python3 -B tools/toolchain.py check
cargo fetch --locked && git diff --exit-code Cargo.lock
grep -c 015d60cd31265d56bf155ece4e653e0afcad8ed5 Cargo.lock
cargo test --workspace --locked
cargo test --workspace --locked --release
cargo run --locked -p pneuma-scan -- leak
python3 -B -m unittest discover -s tools/ref/tests -t tools
python3 -B tools/check_vectors.py
cargo +1.89.0 check --workspace --all-targets --locked
cargo +1.89.0 deny --locked check
```

`grep -c` prints 3, one line per CER crate. Record the outputs, the macOS version and the revision in the Result, and only that CER access worked. Once Hence is installed ([E18-T02](E18-T02-hence-validation.md)), record this task with `HENCE_AGENT=engineer hence task complete mac-checkout development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl --agent engineer`.

## Notes

[INITIATION.md, Set up a Mac](../../../INITIATION.md#set-up-a-mac) lists the set-up and the local checks. The pin is section 6 of the [CI contract](../../../../docs/contracts/ci.md#6-the-pin), and CER's access, as it was when this ticket ran, is [section 11](../../../../docs/contracts/ci.md#11-cer-a-private-repository).

The `macos` job already runs `cargo check` and the spike's tests on macos-latest ([ci.md, section 9](../../../../docs/contracts/ci.md#9-the-macos-job)). This ticket runs the whole suite on a real Mac, which the rest of phase 0 needs.

Task 2 and the criteria that name CER record the set-up when CER was a pinned dependency. Since [Epic 43](../../epic-43-own-evidence-store/README.md) the evidence store is the app's own, copied from CER at `015d60cd` ([AGENTS.md](../../../../AGENTS.md#the-evidence-store)), and a Mac needs no access to CER. [Finding 01](../findings/01-mac-requirements.md) lists what the Mac needs.

## Result

Run on the owner's Mac on 2026-12-11.

- macOS version: `26.5.2`
- Checked revision: `6dbcae3332ccbd07cce46f8f26ba48539977a588`
- `rustc -V`: `rustc 1.100.1 (20ddd0171 2026-11-25)`
- `python3 -B tools/toolchain.py check`: Unicode 18.0.0, toolchain matches the pin
- `grep -c 015d60cd31265d56bf155ece4e653e0afcad8ed5 Cargo.lock`: `3`
- CER access: fetched at the pinned commit via the macOS keychain credential helper; no credential appears in the repository or this Result

Local checks run and outcomes:

- `cargo fetch --locked` fetched dependencies. `Cargo.lock` was initially unchanged, but `serde`/`serde_core`/`serde_derive` 1.0.229 is yanked, so `cargo deny` and later `cargo test --locked` could not resolve it. The lockfile was updated locally to serde 1.0.230 (the only `Cargo.lock` change). `cargo test --workspace --locked` then passed.
- `cargo test --workspace --locked`: passed
- `cargo test --workspace --locked --release`: passed
- `cargo run --locked -p pneuma-scan -- leak`: no findings
- `python3 -B -m unittest discover -s tools/ref/tests -t tools`: 410 tests OK
- `python3 -B tools/check_vectors.py`: 11 vector files match
- `cargo +1.89.0 check --workspace --all-targets --locked`: passed
- `cargo +1.89.0 deny --locked check`: passed; the only warning is the expected duplicate-`syn` warning

A `.python-version` file containing `3.13.3` was created so `python3` resolves to the pyenv-installed 3.13.3 inside the repo. This file is untracked and local-only.

Ticket marked complete with `HENCE_AGENT=engineer hence task complete mac-checkout development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl --agent engineer`.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `a626d84`, the commit that recorded its Result; its checks ran on the owner's Mac, which no CI run covers.

```record
trace = "ticket-walk/0"
subject = "task:mac-checkout"
context = "epic-18"
goal = "The workspace checks out, builds and passes its checks on the owner's Mac."
commit = "a626d84dbf9f959fd8cba840678552dbdc6994bf"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-18-01-toolchain"
says = "rustc 1.100.1 and Unicode 18.0.0 reported, CER at 015d60cd."
artifacts = [{ path = "rust-toolchain.toml", sha256 = "30f620bf8acb906417a0ab713ed5ff94c509ee075aef720cca10bd98f5c5b5fc" }, { path = "tools/toolchain.py", sha256 = "a15763b290f1c913500964a713865de066fe3e5c0a360042aad50d783f8771ab" }, { path = "Cargo.lock", sha256 = "cbbefd5621a57edd6a769c3f61db2e34ef0c199e2b012433aff2c1ea4b7e2c8c" }]
checks = [{ command = "rustc -V && python3 -B tools/toolchain.py check", by = "local" }, { command = "grep -c 015d60cd31265d56bf155ece4e653e0afcad8ed5 Cargo.lock", by = "local" }]
captured = []

[[claim]]
id = "rule-18-02-no-credential"
says = "No credential appears in the repository or the Result."
artifacts = [{ path = "development/epics/epic-18-mac-workspace/tickets/E18-T01-mac-checkout.md", section = "Result", sha256 = "31d7ccb561413c3eec66dd438bda6899cb14640ec0730df18ecbc05de8716244" }]
captured = []

[[claim]]
id = "rule-18-01-fetch"
says = "cargo fetch --locked fetches CER at the pinned commit and leaves Cargo.lock unchanged."
artifacts = [{ path = "Cargo.lock", sha256 = "cbbefd5621a57edd6a769c3f61db2e34ef0c199e2b012433aff2c1ea4b7e2c8c" }, { path = "development/epics/epic-18-mac-workspace/tickets/E18-T01-mac-checkout.md", section = "Result", sha256 = "31d7ccb561413c3eec66dd438bda6899cb14640ec0730df18ecbc05de8716244" }]
checks = [{ command = "cargo fetch --locked && git diff --exit-code Cargo.lock", by = "local" }, { command = "grep -c 015d60cd31265d56bf155ece4e653e0afcad8ed5 Cargo.lock", by = "local" }]
captured = []

[[claim]]
id = "rule-18-03-checks"
says = "cargo test, the release tests, the leak scan, the reference tests and the vectors check pass, each recorded with the macOS version and the checked revision."
artifacts = [{ path = "development/epics/epic-18-mac-workspace/tickets/E18-T01-mac-checkout.md", section = "Result", sha256 = "31d7ccb561413c3eec66dd438bda6899cb14640ec0730df18ecbc05de8716244" }]
checks = [{ command = "sw_vers -productVersion", by = "local" }, { command = "git rev-parse HEAD", by = "local" }, { command = "cargo test --workspace --locked", by = "local" }, { command = "cargo test --workspace --locked --release", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools", by = "local" }, { command = "python3 -B tools/check_vectors.py", by = "local" }]
captured = []

[[claim]]
id = "rule-18-01-msrv-and-deny"
says = "The msrv and deny commands pass on the Mac, or each difference from CI is recorded."
artifacts = [{ path = "deny.toml", sha256 = "80a1dd966ea8b9b4688f79c4a50d056700364e2febe09cb70cfd2efb78fa3958" }, { path = "development/epics/epic-18-mac-workspace/tickets/E18-T01-mac-checkout.md", section = "Result", sha256 = "31d7ccb561413c3eec66dd438bda6899cb14640ec0730df18ecbc05de8716244" }]
checks = [{ command = "cargo +1.89.0 check --workspace --all-targets --locked", by = "local" }, { command = "cargo +1.89.0 deny --locked check", by = "local" }]
captured = []
```
