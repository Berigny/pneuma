# E25-T03 · Place the recovery key and add its screens

## Summary

**Role** engineer. **Target** the recovery key held in the keychain, sealing at each rotation, and the recovery and lock screens. **Depends on** [E25-T01](E25-T01-keychain-store.md) and [E22-T99](../../epic-22-security-and-platform/tickets/E22-T99-finalise.md).

## Tasks

1. Hold the recovery secret in the keychain as E22-T03 settled, never in a file or a log.
2. Seal each new key-file key to the recovery public key at each rotation (`keys.recovery`, question 7's default).
3. Build the recovery screen, which shows the recovery key once, and the lock screen.
4. Test a restore from the recovery key alone after two erasures, and search logs and files for the key afterwards.
5. Put the passphrase question to the owner. Add `argon2` only if a passphrase is offered.

## Acceptance criteria

- [ ] RULE-25-02 and RULE-25-03. Shown once, restores alone.
- [ ] RULE-25-02. A rotation never needs the recovery secret.
- [ ] RULE-25-03. No log, file or second screen holds the recovery key after the flow.
- [ ] The owner's passphrase decision is in `docs/decisions.md`.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-vault
cargo test --locked -p pneuma-app
```

Record the screens checked by hand and the search for the key. Then `HENCE_AGENT=engineer hence task complete recovery-screens development/epics/epic-25-keys-and-signing/epic-25-keys-and-signing.spl --agent engineer`.

## Notes

Question 7 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner), and the recovery-key row of [foundation 11](../../../../docs/foundation.md#11-deferred). [auth.md, section 2](../../../../docs/auth.md#2-the-first-build-no-account) sizes the screens at about 50-100 lines of JavaScript.

`restore` and `keys.recovery` are F5.5's ([E08-T06](../../epic-08-erasure-and-recovery/tickets/E08-T06-recovery-key.md)). The keychain path was checked at [E22-T03](../../epic-22-security-and-platform/tickets/E22-T03-keychain-restore.md) ([finding 01](../findings/01-first-build-keys.md)).

## Result

Pending. Ticket verification not run.
