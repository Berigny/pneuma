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

- [ ] RULE-22-04. Restore from the keychain-held key alone.
- [ ] RULE-22-04. Every surviving blob opens after two erasures, and the erased ones stay unreadable.
- [ ] RULE-22-04. The prototype shows the key once, and no log or file holds it.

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

Pending. Ticket verification not run.
