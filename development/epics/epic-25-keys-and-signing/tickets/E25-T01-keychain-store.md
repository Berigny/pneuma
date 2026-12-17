# E25-T01 · Keep the vault key in the keychain

## Summary

**Role** engineer. **Target** a keychain `KeyStore` and a keychain `Signer` in the app crate (`security-framework` 3.7, macOS only), used for the vault key, the key-encryption keys and checkpoints. **Depends on** [E23-T99](../../epic-23-app-and-ingester/tickets/E23-T99-finalise.md); inside this plan it is a root task (`no-deps-keychain-store`).

## Tasks

1. Add `security-framework` 3.7 to the app crate for macOS, and check it with the deny and msrv jobs.
2. Implement `KeyStore` over the macOS Keychain, holding the vault key and each generation's key-encryption key.
3. Implement the store's `Signer` (`pneuma-store`) with a key held in the keychain, as E22-T02 probed it, and sign checkpoints with it.
4. Keep `MemKeyStore` and the store's `SeedSigner` for tests, and run the vault tests against both stores on the Mac.
5. Record the macOS version and the keychain item attributes used, with no key material.

## Acceptance criteria

- [ ] RULE-25-01. Keychain store and signer behind the seams.
- [ ] RULE-25-01. A checkpoint signed through the keychain signer verifies.
- [ ] RULE-25-01. Key rotation at erasure works with the keychain store as it does with `MemKeyStore`.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo +1.89.0 deny --locked check
cargo test --locked -p pneuma-vault
cargo test --locked -p pneuma-app
```

Then `HENCE_AGENT=engineer hence task complete keychain-store development/epics/epic-25-keys-and-signing/epic-25-keys-and-signing.spl --agent engineer`.

## Notes

The keychain row of [foundation 11](../../../../docs/foundation.md#11-deferred), and [auth.md, section 2](../../../../docs/auth.md#2-the-first-build-no-account).

Rotation, checkpoints and `restore` are F5's ([E08-T01](../../epic-08-erasure-and-recovery/tickets/E08-T01-key-file-rotation.md), [E08-T04](../../epic-08-erasure-and-recovery/tickets/E08-T04-checkpoint-and-export.md), [E08-T06](../../epic-08-erasure-and-recovery/tickets/E08-T06-recovery-key.md)). This ticket only adds stores behind the seams.

## Result

Pending. Ticket verification not run.
