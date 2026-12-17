# E22-T02 · Check signing on macOS

## Summary

**Role** engineer. **Target** one signed binary on the Mac, and a keychain signer probe in `spikes/keychain-probe/` that signs and verifies a synthetic checkpoint. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md); inside this plan it is a root task (`no-deps-signing-check`).

## Tasks

1. Record the owner's choice of signing identity in `docs/decisions.md`, with no key material.
2. Sign a release build of the MCP probe with that identity on the Mac, and verify the signature.
3. In the keychain probe, keep a test signing key in the macOS Keychain through `security-framework` 3.7, and sign through the store's `Signer` trait (`pneuma-store`).
4. Sign a synthetic checkpoint with it, and verify the checkpoint as the vault does.
5. Record the tool versions, the macOS version and each outcome. Delete the test key afterwards.

## Acceptance criteria

- [ ] Signing result recorded with tool versions.
- [ ] The signed binary passes `codesign --verify --strict` on the Mac.
- [ ] A synthetic checkpoint signed through the keychain verifies.
- [ ] No key material or certificate file is in the repository or the Result.

## Verification

On the owner's Mac, from the repository root:

```sh
sw_vers -productVersion
cargo build --manifest-path spikes/mcp-probe/Cargo.toml --locked --release
B=spikes/mcp-probe/target/release/pneuma-mcp-probe
codesign --verify --strict --verbose=2 "$B"
cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked
cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked --test signing -- --nocapture
```

Sign `$B` with the chosen identity before the `codesign --verify` line; the keychain probe's `signing` tests make the identity and try it on a copy of `$B`. The signed run itself is the owner's, by hand, since it trusts the certificate in their own trust settings (the Result, "The owner's one run"):

```sh
cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked --test signing -- --ignored --exact sign_once --nocapture
```

Record the outputs in the Result. Then `HENCE_AGENT=engineer hence task complete signing-check development/epics/epic-22-security-and-platform/epic-22-security-and-platform.spl --agent engineer`.

## Notes

[First slice](../../../../docs/design.md#first-slice) in design 10: one signed binary and a keychain signer. [Foundation 11](../../../../docs/foundation.md#11-deferred): the keychain signer and key store use `security-framework` 3.7, macOS only, behind the `KeyStore` and `Signer` seams.

The signing identity is the owner's (the epic contract's open item). The Result says which kind of identity was used, never a key or a certificate.

[E25-T01](../../epic-25-keys-and-signing/tickets/E25-T01-keychain-store.md) builds the keychain store and signer, and [E25-T04](../../epic-25-keys-and-signing/tickets/E25-T04-signed-binary.md) signs the shipped binary as settled here.

## Result

Run on 2026-12-17 on the owner's Mac, macOS 26.5.2 (25F84) on x86_64, rustc 1.100.1, Xcode 26.5 (17F42), from `main` at `bcbb624` with this change on top. No CI run has passed yet.

**The identity.** The owner chose a self-signed code-signing certificate made on this Mac ([decisions, 2026-12-17](../../../../docs/decisions.md)). No key, certificate, password, IP address or machine name is recorded here or in the repository.

**What was built.** Three new files in the keychain probe, `spikes/keychain-probe/`: `src/signing.rs`, a throwaway keychain of its own (`signing.keychain-db`) and `KeychainSigner`, the store's `Signer` over a store key the keychain holds; `src/codesign.rs`, the certificate, `codesign` and the tool versions; and `tests/signing.rs`, the four tests. `src/lib.rs` names the two modules. No file E22-T03's record pins changed, and no dependency was added: `Cargo.toml` and `Cargo.lock` are as they were.

The keychain follows E22-T03's: a folder that is not an absolute path is refused; the password is 32 random bytes drawn for the keychain and held in memory; Keychain Services is told to show the process no dialog before the keychain is made; every call and tool names this keychain file alone; and the items and the file are deleted at the end, pass or fail, which a test shows with a run that panics with both keys held. The tests compare `security list-keychains -d user` and `security default-keychain -d user` before and after. No dialog appeared on this Mac.

**The certificate.** `/usr/bin/openssl` (LibreSSL 3.3.6) makes an RSA key of 2048 bits with `genrsa`, and `req -x509` a certificate for one day with the common name "pneuma signing check", key usage digital signature and extended key usage code signing, both critical. The key passes from `genrsa`'s output to `req`'s and `security import`'s input in memory and is never in a file. `security import` puts it in the keychain, non-extractable, with `/usr/bin/codesign` the one application its access list trusts; the certificate follows; `security set-key-partition-list` gives the key to Apple's tools. The certificate and openssl's configuration, the only files written, are deleted once imported. The keychain then holds one identity, and a search for trusted identities alone finds none.

**Signing with it: not done.** `codesign --sign "pneuma signing check" --keychain <the keychain> --timestamp=none --force` on a copy of the MCP probe's release build fails with "pneuma signing check: no identity found", and leaves the copy without that signature (`codesign_finds_no_identity_in_the_untrusted_self_signed_certificate`). Two scratch runs, not kept, changed nothing: naming the identity by its certificate's SHA-1 hash, and giving `codesign` alone a search list that holds only the throwaway keychain, through a temporary `HOME`, with the person's own list unchanged. So `codesign` appears to sign only with an identity whose certificate is trusted for code signing. Trusting the certificate changes the person's trust settings, in the user domain with an authorization dialog or in the admin domain with `sudo`, which this check may not do, so it stopped there. The owner's choices to finish it:

1. The owner trusts the certificate for code signing in their own trust settings for one run, approving the dialog themselves, and removes the trust afterwards, which asks again.
2. CI alone: the `macos` runner, a throwaway machine, trusts the certificate in its admin domain with `sudo`, signs and verifies; the Mac's run stays unsigned.
3. Another kind of identity, such as an Apple Development certificate, which Apple's chain makes trusted but which needs an Apple account and the network.

**The owner's one run.** The owner chose the first: "Trust it once, by you" ([decisions, 2026-12-17](../../../../docs/decisions.md), "Owner's decisions: the Mac flush cost and the signing check"). It is the keychain probe's ignored test `sign_once`, which `cargo test` skips and CI never runs, and which the owner runs by hand on their Mac, from the repository root:

```sh
cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked --test signing -- --ignored --exact sign_once --nocapture
```

`trust::sign_once` (`src/trust.rs`) reads the person's search list, default keychain and trust settings in the user and admin domains (`security dump-trust-settings`, with and without `-d`); makes the throwaway keychain and the certificate as above; trusts that certificate for code signing alone in the person's user domain with `security add-trusted-cert -r trustRoot -p codeSign -k <the throwaway keychain> <the certificate>`; signs a copy of the MCP probe's release build; checks it with `codesign --verify --strict --verbose=2`, requiring "valid on disk", "satisfies its Designated Requirement", `Authority=pneuma signing check` and a signature that is not ad hoc; and prints the `codesign -dvv` fields of `codesign::FIELDS`, which hold no key material, with the copy's path given as its file name. Then, pass or fail, and on a panic too, it runs `security remove-trusted-cert <the certificate>` when the trust step said it added the trust, never returned, or left the trust settings changed; deletes the certificate's file and the keychain; and checks that the search list, default keychain and both domains' trust settings equal what it read first. The test also checks that no key or certificate file is left in the run's folder.

What the owner will see: two system dialogs asking for the account's password to change the certificate trust settings, the first to add the trust and the second to remove it. Each may wait 300 seconds before the run closes it and fails, cleaning up. A refused first dialog trusts nothing and brings no second. A refused second leaves the trust; the run then fails, keeps the certificate, which is public, in the temporary folder, and prints the `security remove-trusted-cert` command that removes it. The terminal shows each step (`sign once: ...`), the versions, and on success the `codesign --verify` lines and the `codesign -dvv` fields. The probe's README says the same.

Everything but the trust step is tested here with a stand-in trust step that changes nothing, so `codesign` still finds no identity: the stand-in is asked once and its trust removed once, with the run's own keychain and one certificate in PEM with no key; a refused trust removes nothing; a trust step that panics is still taken away and the keychain deleted; a removal that fails keeps the certificate outside the run's folder and names the command; a relative folder is refused before anything; and the signature check refuses the copy unsigned, signed ad hoc, and changed by one byte. Each leaves the person's search list, default keychain and trust settings as they were. The trust step itself, `UserTrust`, was not run: no trust setting was changed and no dialog raised by this work. The claim `codesign-verify-strict` stays disputed until the owner's run.

**The control: the same build signed ad hoc.** `codesign --sign - --timestamp=none --force` needs no identity. The copy then passes `codesign --verify --strict --verbose=2`: "valid on disk" and "satisfies its Designated Requirement". `codesign -dvv` gives `Identifier=pneuma-mcp-probe-` and a hash, `Format=Mach-O thin (x86_64)`, `Signature=adhoc`, `Info.plist=not bound`, `TeamIdentifier=not set`, `Sealed Resources=none`, and no `Authority`. The copy with one byte changed fails the check (`the_mcp_probe_signed_ad_hoc_verifies_strictly`). The release build is `spikes/mcp-probe/target/release/pneuma-mcp-probe`, built once by the tests with `cargo build --locked --release`; the ticket's Verification first named it `mcp-probe`.

**The checkpoint through the keychain.** The store key is Ed25519, as attestation/0 writes it. Keychain Services holds RSA and elliptic-curve keys (P-256, P-384, P-521) as native keys, not Ed25519 ones, so the store key cannot be a native keychain key: its 32-byte seed is held as a keychain item, a generic password (service `pneuma-signing-check`, account `store-key`), and `KeychainSigner` reads it from the keychain for each signature and signs in memory with the store's `SeedSigner`. In `a_synthetic_checkpoint_signed_through_the_keychain_verifies_as_the_vault_does`:

1. The seed is drawn and held in the keychain; a second is refused. `Vault::init` on `SqliteLog` is given the seed read from the keychain, which the vault seals in its key file as it always does, and two synthetic captures are written.
2. `Vault::checkpoint` is given the `KeychainSigner`, whose public key is the log's genesis key.
3. It is verified as the vault verifies a checkpoint: the anchor file of the newest checkpoint, read back from its bytes, is signed by the store key (`signed_by` gives the genesis signer), `check_anchor_file` finds it `Equal` to the log, and `verify_store` finds nothing.
4. Controls: the anchor with one character of its signature changed is signed by no one; a key held in a second keychain is refused with `S_STORE_KEY` and the log is as it was.
5. The seed, read from the keychain, is in no file under the run's folder, the keychain file, the vault and its sealed key file among them.
6. The item is deleted and no longer found, and the signer then refuses with `S_STORE_KEY`; the keychain file is deleted and gone; the person's search list and default keychain are as they were.

| Check | Command or test | Outcome |
|---|---|---|
| Ticket | `cargo build --manifest-path spikes/mcp-probe/Cargo.toml --locked --release` | pass |
| Ticket | sign with "pneuma signing check", then `codesign --verify --strict --verbose=2` | not met: no identity found |
| Control | sign ad hoc, then `codesign --verify --strict --verbose=2` | pass |
| Ticket | `cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked`, debug and release | pass, 4 tests of signing, 6 of the restore and 2 of CI |
| The one run, built | `cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked --test signing`, on 2026-12-17 from `e3f8ee7` with E22-T05 and this change on top | pass, 10 tests of signing, `sign_once` ignored |
| The one run | `cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked --test signing -- --ignored --exact sign_once --nocapture` | not run: the owner's |
| Probe lint | the probe's `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` | pass |
| Versions | `sw_vers`, `/usr/bin/openssl version`, `pkgutil --pkg-info=com.apple.pkg.CLTools_Executables` | 26.5.2 (25F84); LibreSSL 3.3.6; 26.2.0.0.1.1764812424. `codesign` and `security` print no version. |

**Not checked.**

- The signature with the owner's identity, which waits on the owner's one run, and so Gatekeeper (`spctl`) and the keychain's data protection kind, which needs a signed app.
- Whether `codesign` with `--keychain` finds the identity once its certificate is trusted, with the throwaway keychain outside the search list: the owner's run shows it.
- `security set-key-partition-list` takes the keychain's password only as an argument, so the throwaway keychain's synthetic password is on that command line while it runs.
- `SeedSigner` keeps the seed in memory for one signature and does not clear it; memory and swap were not searched.
- A run killed outright (`SIGKILL`) cannot delete its keychain; it stays in the temporary folder until the system clears it.
- Found while building this: Keychain Services refuses a new keychain at the path of one the same process deleted (`errSecDuplicateKeychain`, -25296). E22-T03's `the_keychain_is_a_throwaway_file_gone_pass_or_fail` makes its failed-run keychain at such a path, so on this Mac that `create` fails, its `unwrap` panics, and the test passes without holding a key. The test here uses a new folder for its failed run and checks that it got as far as holding both keys. E22-T03's files are pinned and were not changed.

In CI, the `macos` job runs these tests in the keychain probe's step (CI contract, reading 59); the probe's `ci` tests check the step is there. At close, the claims cite the tests by id in `test-report-macos`.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:signing-check"
context = "epic-22"
goal = "One binary is signed on the Mac, and the keychain signer (security-framework 3.7) signs and verifies a checkpoint, with the result recorded."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "signing-recorded"
says = "Signing result recorded with tool versions."
artifacts = [{ path = "spikes/keychain-probe/src/codesign.rs" },
             { path = "spikes/keychain-probe/tests/signing.rs" },
             { path = "spikes/keychain-probe/README.md", section = "The owner's one signed run" },
             { path = "development/epics/epic-22-security-and-platform/tickets/E22-T02-signing-check.md", section = "Result" }]
checks = [{ command = "cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked --test signing -- --nocapture", by = "local" }]
captured = []

[[claim]]
id = "codesign-verify-strict"
says = "The signed binary passes codesign --verify --strict on the Mac."
artifacts = [{ path = "spikes/keychain-probe/src/codesign.rs" },
             { path = "spikes/keychain-probe/src/trust.rs" },
             { path = "spikes/keychain-probe/tests/signing.rs" }]
checks = [{ command = "cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked --test signing", by = "local" }]
captured = []
disputed = "codesign finds no identity in the untrusted self-signed certificate; only the ad hoc control passes. Trusting the certificate waits on the owner."

[[claim]]
id = "checkpoint-through-keychain"
says = "A synthetic checkpoint signed through the keychain verifies."
artifacts = [{ path = "spikes/keychain-probe/src/signing.rs" },
             { path = "spikes/keychain-probe/tests/signing.rs" }]
checks = [{ command = "cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked", by = "local" }]
captured = []

[[claim]]
id = "no-key-material"
says = "No key material or certificate file is in the repository or the Result."
artifacts = [{ path = "spikes/keychain-probe/src/codesign.rs" },
             { path = "spikes/keychain-probe/src/signing.rs" },
             { path = "spikes/keychain-probe/src/trust.rs" },
             { path = "spikes/keychain-probe/tests/signing.rs" },
             { path = "docs/decisions.md", section = "Owner's decision: the signing identity for E22-T02" },
             { path = "development/epics/epic-22-security-and-platform/tickets/E22-T02-signing-check.md", section = "Result" }]
checks = [{ command = "cargo run -p pneuma-scan -- leak", by = "local" }]
captured = []
```
