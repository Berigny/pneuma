# Finding 01 · What a Mac needs to build and check pneuma

- **Kind** Fact from the repository's pins and the CI contract.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E18-T01, RULE-18-01, RULE-18-02 and CLAIM-18-01.

## What was checked

- [rust-toolchain.toml](../../../../rust-toolchain.toml) and the `[recorded]` table beside the pin.
- CER's git dependencies in `Cargo.toml`, and their entries in `Cargo.lock`.
- [ci.md](../../../../docs/contracts/ci.md#6-the-pin), sections 6, 7, 9 and 11.
- [AGENTS.md](../../../../AGENTS.md#cer), CER and Commits.

## What was found

| Need | What the repository says |
|---|---|
| Rust | `rust-toolchain.toml` pins 1.100.1 with rustfmt and clippy, and records Unicode 18.0.0. `tools/toolchain.py check` compares both with the running compiler. |
| The msrv and deny jobs | They name 1.89.0: `cargo +1.89.0 check --workspace --all-targets --locked`, and `cargo +1.89.0 deny --locked check` with cargo-deny 0.22.3. |
| CER | Its crates come from CER's private repository at `015d60cd31265d56bf155ece4e653e0afcad8ed5`, and the pin appears three times in `Cargo.lock`. Fetching needs read access, which CI gets from a repository secret (ci.md section 11). CER is never modified. |
| Other tools | Python 3.13 as `python3`, Node 22 for the codes round trip, and cargo-mutants 27.1.0. |
| The macos job | It runs `cargo check` and the spike's tests on macos-latest. It checks the build, not the disk and not the timings (foundation 11). |

## Consequence

The Mac needs rustup with the pinned release and 1.89.0, the tool versions CI uses, and read access to CER through a credential helper. [E18-T01](../tickets/E18-T01-mac-checkout.md) records each version and the macOS version. It records only that CER access worked, never how.
