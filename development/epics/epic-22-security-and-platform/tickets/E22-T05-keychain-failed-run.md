# E22-T05 · Make the keychain probe's failed run hold its key

## Summary

**Role** engineer. **Target** the test `the_keychain_is_a_throwaway_file_gone_pass_or_fail` in `spikes/keychain-probe/tests/restore.rs`. **Depends on** [E22-T03](E22-T03-keychain-restore.md).

**Origin** A finding of [E22-T02](E22-T02-signing-check.md)'s builder, in its Result: Keychain Services refuses a new keychain at the path of one the same process deleted (`errSecDuplicateKeychain`, -25296). E22-T03's test makes its failed-run keychain at the path of the keychain it has just deleted, so on the owner's Mac that `create` inside `catch_unwind` fails, its `unwrap` panics, and the test passes without ever holding a key. The failed run it means to show, a keychain dropped with the recovery key held that still deletes itself, is not reached. E22-T03's record is closed and pins the test file, so the fix is a ticket of its own.

## Tasks

1. Make the failed run's keychain in a new folder under the run's folder, never at the path of the keychain the test deleted.
2. Set a flag inside the failed run once it holds the recovery key and the shown mark, and require it after the run, as E22-T02's `the_signing_keychain_is_a_throwaway_file_gone_pass_or_fail` does.
3. Check after the failed run that its keychain file is gone, that nothing is left under the run's folder, and that the person's search list and default keychain are as they were.
4. Run the probe's tests, fmt and clippy, and say in the Result which of E22-T03's pinned files change.

## Acceptance criteria

- [x] RULE-22-04. The failed run makes its keychain in a new folder, and a flag shows it held the recovery key and the shown mark before it panicked.
- [x] RULE-22-04. After the failed run its keychain file and items are gone, nothing is left under the run's folder, and the person's search list and default keychain are as they were.
- [x] The keychain probe's tests, fmt and clippy pass, and `tests/restore.rs` is the only file of E22-T03's record that changes.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked --test restore -- --exact the_keychain_is_a_throwaway_file_gone_pass_or_fail
cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked
cargo fmt --manifest-path spikes/keychain-probe/Cargo.toml --check
cargo clippy --manifest-path spikes/keychain-probe/Cargo.toml --all-targets --locked -- -D warnings
git diff --stat 2554a6c -- spikes/keychain-probe/src/keychain.rs spikes/keychain-probe/src/synthetic.rs spikes/keychain-probe/src/screen.rs spikes/keychain-probe/src/search.rs spikes/keychain-probe/src/log.rs spikes/keychain-probe/tests/restore.rs spikes/keychain-probe/Cargo.toml spikes/keychain-probe/Cargo.lock crates/pneuma-vault/src/recovery.rs
```

Then a push whose CI run passes, cited under `captured`, and `HENCE_AGENT=engineer hence task complete keychain-failed-run development/epics/epic-22-security-and-platform/epic-22-security-and-platform.spl --agent engineer`.

## Notes

E22-T03's record is as of its pin at `2554a6c`: once this ticket changes `tests/restore.rs`, `plan_walk.py` reads its three claims, each of which pins that file, as changed now. That is a notice, not a failure, and is expected. The snapshot keeps its statuses, and this ticket's record pins the file at its own close.

## Result

Open. Built on 2026-12-17 on the owner's Mac, macOS 26.5.2 (25F84) on x86_64, rustc 1.100.1, from `main` at `e3f8ee7` with this change on top. No CI run has passed yet; the close cites one.

**The finding, seen again.** A scratch run of the old test, not kept, that caught the `create` error instead of unwrapping it: the failed run's `ProbeKeychain::create` at the path of the keychain the test had just deleted failed with keychain status -25296 (`errSecDuplicateKeychain`), and the run never held a key. The old test passed all the same, since `catch_unwind` caught the `unwrap`'s panic.

**The fix (tasks 1 to 3).** In `the_keychain_is_a_throwaway_file_gone_pass_or_fail`, the failed run makes its keychain in `failed-run`, a new folder under the run's folder. Inside the run it holds a new recovery key, marks it shown (`mark_shown` must return true), checks that the keychain holds both items, sets `held`, and panics. After `catch_unwind` the test requires `held`, then that the failed run's keychain file is gone, that nothing is left in the run's folder or in `failed-run` (the keychain file and the lock file Keychain Services keeps beside it), and that the person's search list and default keychain are as they were. The items live in the keychain file, so its deletion is theirs; `ProbeKeychain`'s `Drop` deletes them first, as before. No other test and no source file changed.

**E22-T03's pinned files.** Of the files E22-T03's record pins at `2554a6c`, only `spikes/keychain-probe/tests/restore.rs` changes. `src/keychain.rs`, `src/synthetic.rs`, `src/screen.rs`, `src/search.rs`, `src/log.rs`, `Cargo.toml`, `Cargo.lock`, `crates/pneuma-vault/src/recovery.rs` and E22-T03's Result are as they were. `plan_walk.py` reads E22-T03's three claims, which each pin that file, as changed since `2554a6c`, a notice; its snapshot keeps its statuses.

| Check | Command | Outcome |
|---|---|---|
| The test | `cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked --test restore -- --exact the_keychain_is_a_throwaway_file_gone_pass_or_fail` | pass |
| The probe | `cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked` | pass |
| Probe lint | `cargo fmt --manifest-path spikes/keychain-probe/Cargo.toml --check`, `cargo clippy --manifest-path spikes/keychain-probe/Cargo.toml --all-targets --locked -- -D warnings` | pass |
| Pinned files | `git diff --stat 2554a6c --` E22-T03's pinned files | only `tests/restore.rs` |

No dialog appeared, and the login keychain, the default keychain and the search list were never named. In CI the `macos` job runs the test in the keychain probe's step (CI contract, reading 56); at close the claims cite it by id in `test-report-macos`, `pneuma-keychain-probe::restore::the_keychain_is_a_throwaway_file_gone_pass_or_fail`.

## Closed

**Closed on 2026-12-17.** Put on main as `c7069bf` with no pull request, as the owner asked; main's CI run 50043000947 passed 10 of 10 jobs, and the record is pinned at that commit. The two test claims cite `the_keychain_is_a_throwaway_file_gone_pass_or_fail` by name from that run's `macos` test report. The plan's task `keychain-failed-run` is complete.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:keychain-failed-run"
context = "epic-22"
goal = "The keychain probe's throwaway-keychain test reaches its failed run: it holds the recovery key in a new folder, panics, and its keychain is gone."
commit = "c7069bf49e80e58962d6901f337e6e085c826cad"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-22-04-failed-run-held"
says = "The failed run makes its keychain in a new folder, and a flag shows it held the recovery key and the shown mark before it panicked."
artifacts = [{ path = "spikes/keychain-probe/tests/restore.rs", sha256 = "5adc34cd4c110a4fb142efe656f2a48c4420bb64452095b3b9d0fe095d564dee" }]
checks = [{ command = "cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked --test restore -- --exact the_keychain_is_a_throwaway_file_gone_pass_or_fail", by = "local" }]
captured = [{ run = "50043000947", job = "macos", test = "pneuma-keychain-probe::restore::the_keychain_is_a_throwaway_file_gone_pass_or_fail", report = "2eb9f6dbc2e5afdf7f459d72b18c68b9ef30a497d20120afd2b0db1e68caa12c" }]

[[claim]]
id = "rule-22-04-failed-run-gone"
says = "After the failed run its keychain file and items are gone, nothing is left under the run's folder, and the person's search list and default keychain are as they were."
artifacts = [{ path = "spikes/keychain-probe/tests/restore.rs", sha256 = "5adc34cd4c110a4fb142efe656f2a48c4420bb64452095b3b9d0fe095d564dee" },
             { path = "spikes/keychain-probe/src/keychain.rs", sha256 = "d9ccea77c610b7245984b28f5838e257362428c13eac162de885f702c37eceec" }]
checks = [{ command = "cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked --test restore -- --exact the_keychain_is_a_throwaway_file_gone_pass_or_fail", by = "local" }]
captured = [{ run = "50043000947", job = "macos", test = "pneuma-keychain-probe::restore::the_keychain_is_a_throwaway_file_gone_pass_or_fail", report = "2eb9f6dbc2e5afdf7f459d72b18c68b9ef30a497d20120afd2b0db1e68caa12c" }]

[[claim]]
id = "probe-checks-pass"
says = "The keychain probe's tests, fmt and clippy pass, and tests/restore.rs is the only file of E22-T03's record that changes."
artifacts = [{ path = "spikes/keychain-probe/tests/restore.rs", sha256 = "5adc34cd4c110a4fb142efe656f2a48c4420bb64452095b3b9d0fe095d564dee" },
             { path = "development/epics/epic-22-security-and-platform/tickets/E22-T05-keychain-failed-run.md", section = "Result", sha256 = "16a4a6ca2f335f19e71dcd9380731e22e3fe748b385e96c33d76e4c397b6ffd8" }]
checks = [{ command = "cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked", by = "local" },
          { command = "cargo fmt --manifest-path spikes/keychain-probe/Cargo.toml --check", by = "local" },
          { command = "cargo clippy --manifest-path spikes/keychain-probe/Cargo.toml --all-targets --locked -- -D warnings", by = "local" },
          { command = "git diff --stat 2554a6c -- spikes/keychain-probe/src/keychain.rs spikes/keychain-probe/src/synthetic.rs spikes/keychain-probe/src/screen.rs spikes/keychain-probe/src/search.rs spikes/keychain-probe/src/log.rs spikes/keychain-probe/tests/restore.rs spikes/keychain-probe/Cargo.toml spikes/keychain-probe/Cargo.lock crates/pneuma-vault/src/recovery.rs", by = "local" }]
captured = [{ run = "50043000947", job = "macos" }]
```
