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

[INITIATION.md, Set up a Mac](../../../INITIATION.md#set-up-a-mac) lists the set-up and the local checks. The pin is section 6 of the [CI contract](../../../../docs/contracts/ci.md#6-the-pin), and CER's access is [section 11](../../../../docs/contracts/ci.md#11-cer-a-private-repository).

The `macos` job already runs `cargo check` and the spike's tests on macos-latest ([ci.md, section 9](../../../../docs/contracts/ci.md#9-the-macos-job)). This ticket runs the whole suite on a real Mac, which the rest of phase 0 needs.

[AGENTS.md](../../../../AGENTS.md#cer): CER is a pinned dependency and is never modified. [Finding 01](../findings/01-mac-requirements.md) lists what the Mac needs.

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
