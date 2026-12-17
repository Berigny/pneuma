# Keychain probe

The probe of [E22-T03](../../development/epics/epic-22-security-and-platform/tickets/E22-T03-keychain-restore.md), [E22-T02](../../development/epics/epic-22-security-and-platform/tickets/E22-T02-signing-check.md) and [E22-T05](../../development/epics/epic-22-security-and-platform/tickets/E22-T05-keychain-failed-run.md), macOS only. Its own workspace, with its own lock file, so no workspace crate takes `security-framework`.

- `tests/restore.rs`: a synthetic vault's recovery key held in a throwaway keychain, a restore from it alone after two erasures, and the show-once screen (E22-T03, and E22-T05's failed run).
- `tests/signing.rs`: a test store key held in a throwaway keychain signing a synthetic checkpoint through the store's `Signer`; a self-signed code-signing certificate that `codesign` will not use while it is untrusted; the MCP probe's release build signed ad hoc as the control; and the owner's one signed run (E22-T02).
- `tests/ci.rs`: the CI steps that run the tests above.

Every test makes its own keychain file in a temporary folder, with a password drawn for it and held only in memory, tells Keychain Services to show the process no dialog, names that keychain alone, and deletes it at the end, pass or fail. None reads or changes the login keychain, the default keychain or the search list. Run them from the repository root:

```sh
cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked
```

## The owner's one signed run

`codesign` signs only with an identity whose certificate is trusted for code signing. The owner chose to trust the self-signed certificate once, approving the system's dialog themselves ([decisions](../../docs/decisions.md), 2026-12-17). That run is the ignored test `sign_once`, which the command above skips and CI never runs. The owner runs it by hand, on their Mac, from the repository root:

```sh
cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked --test signing -- --ignored --exact sign_once --nocapture
```

It builds the MCP probe for release if it is not built, then, in a temporary folder:

1. reads the person's search list, default keychain and trust settings (user and admin domains);
2. makes a throwaway keychain and the certificate "pneuma signing check" in it, as the signing tests do;
3. runs `security add-trusted-cert -r trustRoot -p codeSign -k <the throwaway keychain> <the certificate>`, which trusts that certificate for code signing alone, in the person's own (user) trust settings;
4. signs a copy of the MCP probe with it, runs `codesign --verify --strict --verbose=2`, and reads the fields of `codesign -dvv` that hold no key material;
5. then, pass or fail, runs `security remove-trusted-cert <the certificate>`, deletes the certificate's file and the keychain, and checks that the search list, default keychain and trust settings are as they were in step 1.

**What the owner sees.** Two system dialogs, each asking for the account's password (or Touch ID, where the Mac offers it) to change the certificate trust settings: the first in step 3, to add the trust; the second in step 5, to remove it. Approve both. Each waits up to 300 seconds; a dialog left unanswered then is closed by the run, which fails and still cleans up. If the first is refused, nothing was trusted and no second dialog comes. If the second is refused, the trust stays: the run fails, keeps the certificate (public, no key) in the temporary folder and prints the `security remove-trusted-cert` command that removes it. No other dialog is expected: the key's access list names `codesign` alone, and the probe tells Keychain Services to show no dialog.

The terminal shows each step as `sign once: ...`, the versions as `version: ...`, and, when it signs, `codesign --verify: pneuma-mcp-probe: valid on disk`, `... satisfies its Designated Requirement`, and `codesign -dvv:` lines such as `Authority=pneuma signing check`, `Signature size=...` and `TeamIdentifier=not set`. The test passes only when the copy verifies, is signed by "pneuma signing check" and not ad hoc, and the settings of step 1 are unchanged. Nothing it prints is key material; the paths it prints are temporary ones.

A run killed outright (`SIGKILL`) cannot clean up. Then the trust setting stays, and the keychain stays in the temporary folder until the system clears it.
