# E25-T02 · Add the optional Touch ID or device-password lock

## Summary

**Role** engineer. **Target** an optional lock that makes the keychain ask for Touch ID or the device password before the vault key is used. **Depends on** [E25-T01](E25-T01-keychain-store.md).

## Tasks

1. Add a setting that turns the lock on or off. It is off until the person turns it on.
2. When it is on, store the vault key with the keychain's access flags that ask for Touch ID or the device password before use.
3. Re-store the key with the new flags when the setting changes, behind the `KeyStore` seam.
4. Test on the Mac: with the lock on, a use is refused until Touch ID or the password succeeds; with it off, nothing asks.

## Acceptance criteria

- [ ] RULE-25-01. The lock works through the keychain's access flags, behind the KeyStore seam.
- [ ] RULE-25-01. With the lock on, the vault key is not used until Touch ID or the device password succeeds.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-app
```

The prompt needs a person at the Mac. Record the manual check of each case in the Result. Then `HENCE_AGENT=engineer hence task complete device-lock development/epics/epic-25-keys-and-signing/epic-25-keys-and-signing.spl --agent engineer`.

## Notes

[auth.md, section 2](../../../../docs/auth.md#2-the-first-build-no-account): an optional Touch ID or device-password lock, through the keychain's access flags.

## Result

Pending. Ticket verification not run.
