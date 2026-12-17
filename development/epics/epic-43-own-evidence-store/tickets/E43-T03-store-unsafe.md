# E43-T03 · Allow unsafe code in pneuma-store only on its five libc blocks

## Summary

**Role** engineer. **Target** `crates/pneuma-store/Cargo.toml` and the five `unsafe` blocks in `src/sqlite/lease.rs`, `src/sqlite/mod.rs`, `src/export.rs` and `src/files.rs`. **Depends on** [E43-T02](E43-T02-retire-cer.md).

**Origin** The review of Epic 43 ([finding 02](../findings/02-review.md), R04, "should"): `pneuma-store`'s manifest sets no `[lints.rust]`, so `unsafe_code`, which the workspace forbids, is allowed in the whole crate, where five blocks need it: `libc::geteuid` twice in `src/` and `libc::mkfifo` three times in unit tests. The owner took the recommended fix on 2026-12-17 ([`docs/decisions.md`](../../../../docs/decisions.md), "Owner's decisions on the review of Epic 43"): deny `unsafe_code` in the manifest and allow it, with its reason, only on the five blocks. E43-T99 could not make the change, since E43-T01's pinned record cites these files.

## Tasks

1. Deny `unsafe_code` in `pneuma-store`'s manifest, under `[lints.rust]`, and say why it is denied rather than forbidden.
2. Put `#[allow(unsafe_code, reason = "...")]` on each of the five blocks, on the statement or block that holds it, and nowhere else.
3. Add a test that fails if the deny goes, if `unsafe_code` is allowed anywhere else in the crate, or if an attribute is not on its block.
4. Check that no byte the store writes changes, and that the workspace's checks pass.
5. Keep `.cargo/mutants.toml`'s exclusions pinned to a line on the same mutants where a line moves, and compare `cargo mutants --list` with and without the config before and after (finding 02, R07).

## Acceptance criteria

- [x] RULE-43-04. `pneuma-store`'s manifest sets `unsafe_code = "deny"` under `[lints.rust]`, each of the five blocks carries `#[allow(unsafe_code, reason = "...")]`, nothing else in the crate allows unsafe code, and `tests/unsafe_code.rs` checks it.
- [x] RULE-43-03. No byte the store writes changes: `evidence/` is unchanged, `evidence/SHA256SUMS` and the `provenance` test pass, and no vector or scenario changes.
- [x] RULE-43-04. The workspace's tests, clippy with `-D warnings`, fmt, the scans and the build at Rust 1.89 pass.

## Verification

From the repository root:

```sh
grep -A1 '^\[lints.rust\]' crates/pneuma-store/Cargo.toml
cargo test -p pneuma-store --test unsafe_code --locked
cargo test -p pneuma-evidence --test provenance --locked
git diff --stat origin/main -- evidence spikes/vectors 'crates/*/scenarios' schemas tools/vectors.toml
python3 -B tools/check_vectors.py
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo +1.89.0 check --workspace --all-targets --locked
cargo run --locked -p pneuma-scan -- leak
cargo mutants --list -p pneuma-store
cargo mutants --list -p pneuma-store --no-config
python3 -I development/tools/plan_walk.py --strict development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl
```

Then a push whose CI run passes, cited under `captured`, and `HENCE_AGENT=engineer hence task complete store-unsafe development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl --agent engineer`.

## Notes

The change adds attributes and changes no logic, so it adds no mutant: cargo-mutants makes none from an attribute, a `let` in a unit test or a test file. It moves two lines that `.cargo/mutants.toml` names by number, which the Result records.

`deny` and not `forbid`: a `forbid` cannot be lifted by an `allow` on a block. A `deny` can be lifted anywhere, so the test, not the lint, keeps the `allow` to the five blocks.

E43-T01's record is as of its pin: once this ticket changes `crates/pneuma-store/Cargo.toml`, the four source files and `.cargo/mutants.toml`, `plan_walk.py` reads its claims `rule-43-01-copied` and `rule-43-06-mutants` as now defeated, which is expected. Its snapshot at `3166247` keeps its statuses, and this ticket's record pins the files at its own close.

## Result

Open. Built on 2026-12-17 on the owner's Mac, from `8fcb5ed`. No CI run has passed yet; the close cites one.

**The lint (tasks 1 and 2).** `pneuma-store`'s manifest now has `[lints.rust]` with `unsafe_code = "deny"`, and its comment says the crate takes the workspace's lints but for `unwrap_used`, with `unsafe_code` denied rather than forbidden. Each of the five blocks carries `#[allow(unsafe_code, reason = "...")]`, beside its `// SAFETY:` comment, which stays:

| Block | Where the attribute sits |
|---|---|
| `geteuid` in `give_to_store_owner`, `src/sqlite/lease.rs` | the `if` statement that holds it |
| `geteuid` in `owns`, `src/sqlite/mod.rs` | the `#[cfg(unix)]` block that holds it: an attribute cannot sit on the operand of `==` on stable Rust |
| `mkfifo` in a unit test of `src/sqlite/mod.rs` | a new `let made = unsafe { ... };`, then `assert_eq!(made, 0)`: an attribute on a macro statement is ignored |
| `mkfifo` in a unit test of `src/files.rs` | the same `let` |
| `mkfifo` in a unit test of `src/export.rs` | the closure's tail block, which rustfmt now spreads over three lines |

Outside the two unit tests' `let`, no line of code changed. With one attribute taken out, `cargo check -p pneuma-store` fails with "usage of an `unsafe` block", so the deny holds. The crate's README says the same in its provenance note.

**The test (task 3).** `crates/pneuma-store/tests/unsafe_code.rs` reads the manifest and every `.rs` file under `src/` and `tests/`, and fails if `[lints.rust]` does not deny `unsafe_code`, if `unsafe_code` is named in code other than by the attribute, if the attributes or the lines that start unsafe code are not one in `export.rs`, one in `files.rs`, one in `lease.rs` and two in `sqlite/mod.rs`, or if an attribute is more than four lines above its block. An `#[allow(unsafe_code, reason = "x")]` put on a new function in `src/clock.rs` failed it.

**Bytes (task 4).** No file under `evidence/`, `spikes/vectors`, the crates' `scenarios`, `schemas` or `tools/vectors.toml` differs from `8fcb5ed`, every line of `evidence/SHA256SUMS` checks, and the `provenance` test and `tools/check_vectors.py` pass. The change is in attributes and two unit tests, so no byte the store writes can change.

**Mutants (task 5).** The two attributes in `src/` each add a line above an exclusion that `.cargo/mutants.toml` pins to a line: `frozen`'s `|` made `&` moves from `sqlite/mod.rs:851:9` to `852:9`, and the non-Unix `still_named` from `lease.rs:242` to `243`. The config now names the new lines. Without that, the old line 851 picked `frozen`'s other `|` and `still_named`'s mutant came back (705 listed against 704). With it, `cargo mutants --list -p pneuma-store` gives the same 704 mutants as at `8fcb5ed` and `--no-config` the same 729, each the same mutant with its line numbers taken out. The change adds no mutant.

**The plan.** `store-unsafe` needs `retire-cer`, and `finalise` and the closure rule need it. `plan_walk.py --strict` on Epic 43's plan gives 0 problems. Against `8fcb5ed`, `plan_walk.py --no-hence --offline` over every plan differs only in Epic 43: one more literal, E43-T99's claims now wait on `plan_ready`, and E43-T01's record reads as now defeated in `rule-43-01-copied`, through `crates/pneuma-store/Cargo.toml`, and in `rule-43-06-mutants`, through the four source files and `.cargo/mutants.toml` beside the `mutants.yml` it already named. Those are this ticket's files, as expected, and E43-T01's snapshot at `3166247` keeps its statuses. The other records that pin `.cargo/mutants.toml` (E01-T01, E07-T01 to T05 and T07, E09-T01 and T02) read as they did, since the file had already changed since their pins.

| Check | Outcome |
|---|---|
| `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| `cargo test --workspace --locked`, debug | 1,308 passed, 2 ignored, 0 failed |
| `cargo +1.89.0 check --workspace --all-targets --locked` | pass |
| `cargo test -p pneuma-store --test unsafe_code`; `-p pneuma-evidence --test provenance` | pass |
| `cd evidence && shasum -a 256 -c SHA256SUMS`; `python3 -B tools/check_vectors.py` | pass |
| `pneuma-scan` leak, primes, deletes, deps and purity; commits over `origin/main..HEAD` | no findings |
| `cargo mutants --list -p pneuma-store`, with and without the config, against `8fcb5ed` | 704 and 729, the same mutants |
| `spl_lint.py`; `plan_walk.py --no-hence --offline --strict` on every plan; `hence plan validate --strict` on Epic 43 (Hence 0.7.0) | pass |

Not run here: the release tests, deny and the mutants run, which CI runs.

## Closed

**Closed on 2026-12-17.** Put on main as `2f28048` with no pull request, as the owner asked; main's CI run 49978953330 passed 10 of 10 jobs, and the record is pinned at that commit. The plan's task `store-unsafe` is complete.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:store-unsafe"
context = "epic-43"
goal = "pneuma-store denies unsafe code and allows it, with its reason, only on the five blocks that call libc, with every byte the store writes kept."
commit = "2f28048e1c9ef7b600a43d201d83ffeac490c68e"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-43-04-unsafe-on-five-blocks"
says = "pneuma-store's manifest sets unsafe_code = \"deny\" under [lints.rust], each of the five blocks carries #[allow(unsafe_code, reason = \"...\")], nothing else in the crate allows unsafe code, and tests/unsafe_code.rs checks it."
artifacts = [{ path = "crates/pneuma-store/Cargo.toml", sha256 = "b293fb8093e05bea7b994a290524c7a2d7ddb96d2b4a0338a731671954648ec4" },
             { path = "crates/pneuma-store/src/sqlite/lease.rs", sha256 = "6c3942e0d35b585c8803fb815d980cff287ca0b56d68db337b5da5918fcef151" },
             { path = "crates/pneuma-store/src/sqlite/mod.rs", sha256 = "7788fbf7f9339dfc091fc2aee17ff5a29334436ee093bdfc214dd452aa3e1a69" },
             { path = "crates/pneuma-store/src/export.rs", sha256 = "7bf97cda2a55ff33fd620091ba88355242bc4ccb2020ee59cbdb0a3c28687215" },
             { path = "crates/pneuma-store/src/files.rs", sha256 = "23c600552ac15a0a37dd2a361b0a481870606d972da23f431fb4a757c233a4ed" },
             { path = "crates/pneuma-store/tests/unsafe_code.rs", sha256 = "c3bf2d8064475c2e4c9484d1f560d0bac7ed070fab0860201d07e96090295dbe" },
             { path = ".cargo/mutants.toml", sha256 = "8b5221a0ec720c03cc861a0619b6d72591a91f48a60a26e054230344f8490ef0" }]
checks = [{ command = "cargo test -p pneuma-store --test unsafe_code --locked", by = "local" },
          { command = "cargo check -p pneuma-store --all-targets --locked", by = "local" },
          { command = "cargo mutants --list -p pneuma-store", by = "local" },
          { command = "cargo mutants --list -p pneuma-store --no-config", by = "local" }]
captured = [{ run = "49978953330", job = "rust" }]

[[claim]]
id = "rule-43-03-bytes-kept"
says = "No byte the store writes changes: evidence/ is unchanged, evidence/SHA256SUMS and the provenance test pass, and no vector or scenario changes."
artifacts = [{ path = "evidence/SHA256SUMS", sha256 = "4eed0e65c76af6156205e2824c609ebb40d9d667b4bccbe2d09f427ac6f8d638" },
             { path = "crates/pneuma-evidence/tests/provenance.rs", sha256 = "ec2cb0224fe82db9598e2a96b9f172fbbf6dd95097a8f6f90e8850922c7a1946" },
             { path = "tools/vectors.toml", sha256 = "ac2a36bdee9bfe37c7655840207cd40913127c1d6dbf7bdea5efa65ffdbdfe4b" }]
checks = [{ command = "cargo test -p pneuma-evidence --test provenance --locked", by = "local" },
          { command = "cd evidence && shasum -a 256 -c SHA256SUMS", by = "local" },
          { command = "git diff --stat 8fcb5ed HEAD -- evidence spikes/vectors 'crates/*/scenarios' schemas tools/vectors.toml", by = "local" },
          { command = "python3 -B tools/check_vectors.py", by = "local" }]
captured = [{ run = "49978953330", job = "rust" }, { run = "49978953330", job = "vectors" }]

[[claim]]
id = "rule-43-04-checks-pass"
says = "The workspace's tests, clippy with -D warnings, fmt, the scans and the build at Rust 1.89 pass."
artifacts = [{ path = "crates/pneuma-store/Cargo.toml", sha256 = "b293fb8093e05bea7b994a290524c7a2d7ddb96d2b4a0338a731671954648ec4" },
             { path = "crates/pneuma-store/README.md", sha256 = "b1ba738b1ea073b16f30aa8a561433114aa3bb69c6c16b4ac6170e7bbf8ae50b" },
             { path = "development/epics/epic-43-own-evidence-store/tickets/E43-T03-store-unsafe.md", section = "Result", sha256 = "46786bf242448d6b01a861bcc9c117b6c2e178efbee32c6b270c4fc9deef2016" }]
checks = [{ command = "cargo fmt --all --check", by = "local" },
          { command = "cargo clippy --workspace --all-targets --locked -- -D warnings", by = "local" },
          { command = "cargo test --workspace --locked", by = "local" },
          { command = "cargo +1.89.0 check --workspace --all-targets --locked", by = "local" },
          { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }]
captured = [{ run = "49978953330", job = "rust" }, { run = "49978953330", job = "scan" }, { run = "49978953330", job = "purity" }, { run = "49978953330", job = "msrv" }]
```
