# E22-T03 · Test key restore with the keychain

## Summary

**Role** engineer. **Target** the keychain probe extended to hold a synthetic vault's recovery key, restore from it after two erasures, and a show-once screen prototype. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and [E08-T99](../../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md); inside this plan it is a root task (`no-deps-keychain-restore`).

## Tasks

1. Make a synthetic vault with `pneuma-vault`, and hold its recovery key in the macOS Keychain through `security-framework` 3.7, never in a file.
2. Write records, then erase two of them, so the key file rotates twice.
3. Restore from the keychain-held recovery key alone into an empty key store, and check that every surviving blob opens and the erased ones do not.
4. Build a show-once screen prototype that shows the recovery key once and never again.
5. Search the probe's logs and files for the key after the run, then delete the test key.

## Acceptance criteria

- [x] RULE-22-04. Restore from the keychain-held key alone.
- [x] RULE-22-04. Every surviving blob opens after two erasures, and the erased ones stay unreadable.
- [x] RULE-22-04. The prototype shows the key once, and no log or file holds it.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-vault
cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked
```

Record the outcomes and the macOS version in the Result. Then `HENCE_AGENT=engineer hence task complete keychain-restore development/epics/epic-22-security-and-platform/epic-22-security-and-platform.spl --agent engineer`.

## Notes

"Key restore" in the security checks of [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes). The Security: key restore row of [foundation 8.1](../../../../docs/foundation.md#81-phase-0-items) leaves the keychain and the show-once screen outside, with question 7 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner).

[auth.md, section 2](../../../../docs/auth.md#2-the-first-build-no-account): the recovery key is shown once; `argon2` only if a passphrase is offered.

`restore` and `keys.recovery` are F5.5's ([E08-T06](../../epic-08-erasure-and-recovery/tickets/E08-T06-recovery-key.md)), with question 7's default: each new key-file key is sealed to the recovery public key, so a rotation never needs the recovery secret.

The recovery screens that ship are [E25-T03](../../epic-25-keys-and-signing/tickets/E25-T03-recovery-screens.md)'s.

## Result

Run on 2026-12-17 on the owner's Mac, macOS 26.5.2 (25F84) on x86_64, rustc 1.100.1, from `main` at `3166247` with this change on top. No CI run has passed yet.

Built `spikes/keychain-probe/`, the crate `pneuma-keychain-probe` in its own workspace with its own lock file, as the MCP probe is. It depends on `pneuma-vault` and the crates it writes through by path, and on `security-framework` 3.7.0 (with `security-framework-sys` 2.17.0, `core-foundation` 0.10.1 and `core-foundation-sys` 0.8.7). Nothing in `pneuma-vault` changed: the probe uses its public calls only.

**The keychain.** Each test makes its own keychain file, `probe.keychain-db`, in a temporary folder, through `CreateOptions::create` with a password of 32 random bytes drawn for that keychain and held only in memory, and unlocks it with that password before each call. Before the first keychain is made, the probe calls `SecKeychain::disable_user_interaction` and holds it for the rest of the process, so a call that would ask the person for anything fails instead of opening a dialog; the tests check `user_interaction_allowed()` is false. Every call names this keychain alone: the login keychain, the default keychain and the search list are never named, and the tests compare `security list-keychains -d user` and `security default-keychain -d user` before and after. At the end the probe deletes its items, then the file through `/usr/bin/security delete-keychain`, and checks the file is gone; a probe keychain dropped on a failed run does the same, which a test shows with a run that panics with the key held. A relative folder is refused: Keychain Services reads a relative path from `~/Library/Keychains`, which a scratch run outside the probe showed by making a keychain file under `~/Library` on this Mac, deleted by hand at once, with the login keychain and the search list unchanged.

**The run** (`the_run_restores_from_the_keychain_alone_and_leaves_the_key_nowhere`):

1. A recovery secret of 32 bytes is drawn and held in the keychain as a generic password (service `pneuma-keychain-probe`, account `recovery-key`); the probe keeps only its public key and clears the bytes. `Vault::init` on `SqliteLog` is given that public key, with the store key's seed drawn and sealed in the key file (`pneuma-keys/1`).
2. The show-once screen shows the key.
3. Three captures write six blobs. Capture 1's turn and capture 3's prompt are erased, their blob files copied aside first; the key file goes from generation 1 to 2 to 3, and each change writes `keys.recovery` with `X25519Seal`.
4. The key store's folder is deleted. Into an empty key store, `restore` with the secret read from the keychain alone puts generation 3 from `keys.recovery`.
5. The vault opens with the new key store. The four surviving blobs open to their words and verify as hits; both erased records open as erased, with no bytes; the restored key file holds four data keys, neither erased blob's, and none opens either file kept aside. The restored vault signs a checkpoint with the store key the key file seals, the same public key as before, and `verify_store` finds nothing.
6. The screen, asked again, shows no key.
7. The key, read from the keychain, is searched for in every file under the run's folder: the vault, the restored key store, the probe's log, the copies kept aside and the keychain file. Each 8-byte piece is looked for raw, in lowercase and uppercase hex and as a line of the screen. None is found in any file, nor on the second screen; the first screen holds each line once.
8. The key's item is deleted and no longer found; the keychain file is deleted and gone; the person's search list and default keychain are as they were.

A control restores with another secret: it fails and leaves the key store empty, and the keychain-held key then restores generation 1. Another control plants each form of a key in nested files and the search finds every one.

**The show-once screen.** `screen::show_once` first adds a second item, account `recovery-key-shown`, which Keychain Services refuses when it is there; only when that add succeeds does it read the key and write the screen: a heading, the 64 hex digits in four lines of four groups, and the advice that it is shown now and never again. Every later call writes that the key was shown and no key. Marking first means a screen cut short after the mark shows nothing rather than showing the key twice, which a test shows with no key held. The screen writes to the terminal it is given; in the tests that is memory, never a file. It is text, not the viewer's screen: the screens that ship are E25-T03's.

| Check | Command or test | Outcome |
|---|---|---|
| Ticket | `cargo test --locked -p pneuma-vault` | pass, every test (in the workspace run below) |
| Ticket | `cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked`, debug and release | pass, 6 tests of the run and 2 of CI |
| Workspace | `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --all --check` | pass |
| Probe lint | the probe's `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` | pass |
| deny | `cargo +1.89.0 deny --manifest-path spikes/keychain-probe/Cargo.toml --locked --config deny.toml check`, and `cargo tree -i chrono` finds none | pass |
| 1.89 | `cargo +1.89.0 check --manifest-path spikes/keychain-probe/Cargo.toml --all-targets --locked` | pass (not in CI) |
| Scans | `pneuma-scan` `leak`, `primes`, `deletes`, `rules`, `deps`, `purity` | no findings |

**Not checked.**

- The keychain is a file-based keychain through `os::macos`, the calls Apple marks as legacy. The data protection keychain needs a signed app with a keychain access group, which an unsigned test binary does not have, so the probe cannot try it; which keychain the app uses is E25-T01's, after E22-T02's signing identity.
- The key in memory: `CreateOptions` copies the keychain's password into a string it does not clear, and Keychain Services frees a password it returns without clearing it. Memory and swap were not searched.
- The search covers the run's folder only. The tests never print the key, but the test harness's captured output and CI's job log were not searched.
- A run killed outright (`SIGKILL`) cannot delete its keychain; the file stays in the temporary folder until the system clears it.
- No dialog was seen on this Mac, and no call failed with `errSecInteractionNotAllowed`; that is the evidence that none would have opened.
- No access-control flags (Touch ID or the device password) are set on the items; that lock is E25-T02's.

In CI, the `macos` job runs the probe's tests through the test report's prefix, after the MCP probe's, and the `deny` job checks its graph under `deny.toml` with `chrono` refused last ([CI contract](../../../../docs/contracts/ci.md), reading 56). The probe's `ci` tests check that both steps are there. At close, the claims cite the tests by id in `test-report-macos`.

## Closed

**Closed on 2026-12-17.** Pull request 40 passed 29 of 29 checks at `2d0b29a`. Merged to main as `2554a6c`, whose CI run 49948382486 passed 10 of 10 jobs; the record is pinned at that commit. Each claim cites the probe's tests by name from that run's `macos` test report, which ran on CI's macOS runner. The plan's task `keychain-restore` is complete.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:keychain-restore"
context = "epic-22"
goal = "A recovery key held in the keychain restores every surviving blob after two erasures, and a show-once screen prototype shows it once."
commit = "2554a6c9bb547f9715800f0e677ffd901f2d79fc"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-22-04-restore-alone"
says = "Restore from the keychain-held key alone."
artifacts = [{ path = "spikes/keychain-probe/src/keychain.rs", sha256 = "d9ccea77c610b7245984b28f5838e257362428c13eac162de885f702c37eceec" },
             { path = "spikes/keychain-probe/tests/restore.rs", sha256 = "f390917a8af9efa1e1f495eac05c93eacc5063383203e9245b99421468777ee7" },
             { path = "spikes/keychain-probe/Cargo.toml", sha256 = "8bb33dc8062b5a90f1c314e74817d74f7abb48ae961aba5799d6dc9030f57a59" },
             { path = "spikes/keychain-probe/Cargo.lock", sha256 = "73534938d25500f887ec611914b75ba6e4b42499f20c528d99161d75d583cacf" },
             { path = "crates/pneuma-vault/src/recovery.rs", sha256 = "ac2bca3f2a96298202ca5b028ba29d958df2786b032c2c2bacfbf180d61ba3ed" },
             { path = "development/epics/epic-22-security-and-platform/tickets/E22-T03-keychain-restore.md", section = "Result", sha256 = "98a9e5623285b61b411b99b11f333cf4e2df16df6cc3c01958d5e335b942d895" }]
checks = [{ command = "cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked", by = "local" },
          { command = "cargo test --locked -p pneuma-vault", by = "local" }]
captured = [{ run = "49948382486", job = "macos", test = "pneuma-keychain-probe::restore::the_run_restores_from_the_keychain_alone_and_leaves_the_key_nowhere", report = "ae320431815215e43ae9f3d3087cd9b2aa45f20f4e658567fc1051e2631f0b47" }, { run = "49948382486", job = "macos", test = "pneuma-keychain-probe::restore::the_held_key_is_the_one_the_vault_carries_and_no_other_restores", report = "ae320431815215e43ae9f3d3087cd9b2aa45f20f4e658567fc1051e2631f0b47" }, { run = "49948382486", job = "macos", test = "pneuma-keychain-probe::restore::the_keychain_is_a_throwaway_file_gone_pass_or_fail", report = "ae320431815215e43ae9f3d3087cd9b2aa45f20f4e658567fc1051e2631f0b47" }]

[[claim]]
id = "rule-22-04-two-erasures"
says = "Every surviving blob opens after two erasures, and the erased ones stay unreadable."
artifacts = [{ path = "spikes/keychain-probe/src/synthetic.rs", sha256 = "1cd1c4089677f5a1d8cdae57b57505e03f855aeb73c82308ec67838592dbfa71" },
             { path = "spikes/keychain-probe/tests/restore.rs", sha256 = "f390917a8af9efa1e1f495eac05c93eacc5063383203e9245b99421468777ee7" },
             { path = "development/epics/epic-22-security-and-platform/tickets/E22-T03-keychain-restore.md", section = "Result", sha256 = "98a9e5623285b61b411b99b11f333cf4e2df16df6cc3c01958d5e335b942d895" }]
checks = [{ command = "cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked", by = "local" }]
captured = [{ run = "49948382486", job = "macos", test = "pneuma-keychain-probe::restore::the_run_restores_from_the_keychain_alone_and_leaves_the_key_nowhere", report = "ae320431815215e43ae9f3d3087cd9b2aa45f20f4e658567fc1051e2631f0b47" }]

[[claim]]
id = "rule-22-04-shown-once"
says = "The prototype shows the key once, and no log or file holds it."
artifacts = [{ path = "spikes/keychain-probe/src/screen.rs", sha256 = "9dfc6f72bc61278aab13b91f5b883f59b872c0a640e609f36fb8809dad864fa8" },
             { path = "spikes/keychain-probe/src/search.rs", sha256 = "a7e9fb6d09ffc1eb5a58b592716af200ebbba1968313f093b8590ecc6176b97b" },
             { path = "spikes/keychain-probe/src/log.rs", sha256 = "b155549f43bb4a887a79e7f28932ca5981271103842409a83eff4b209a3a7007" },
             { path = "spikes/keychain-probe/tests/restore.rs", sha256 = "f390917a8af9efa1e1f495eac05c93eacc5063383203e9245b99421468777ee7" },
             { path = "development/epics/epic-22-security-and-platform/tickets/E22-T03-keychain-restore.md", section = "Result", sha256 = "98a9e5623285b61b411b99b11f333cf4e2df16df6cc3c01958d5e335b942d895" }]
checks = [{ command = "cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked", by = "local" }]
captured = [{ run = "49948382486", job = "macos", test = "pneuma-keychain-probe::restore::the_screen_shows_the_key_once", report = "ae320431815215e43ae9f3d3087cd9b2aa45f20f4e658567fc1051e2631f0b47" }, { run = "49948382486", job = "macos", test = "pneuma-keychain-probe::restore::a_screen_cut_short_after_the_mark_never_shows_the_key", report = "ae320431815215e43ae9f3d3087cd9b2aa45f20f4e658567fc1051e2631f0b47" }, { run = "49948382486", job = "macos", test = "pneuma-keychain-probe::restore::the_search_finds_the_key_in_each_form", report = "ae320431815215e43ae9f3d3087cd9b2aa45f20f4e658567fc1051e2631f0b47" }, { run = "49948382486", job = "macos", test = "pneuma-keychain-probe::restore::the_run_restores_from_the_keychain_alone_and_leaves_the_key_nowhere", report = "ae320431815215e43ae9f3d3087cd9b2aa45f20f4e658567fc1051e2631f0b47" }]
```
