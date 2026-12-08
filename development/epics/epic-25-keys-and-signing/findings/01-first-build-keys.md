# Finding 01 · The first build keeps keys in the keychain with no account

- **Kind** Fact from the account plan and the foundation.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E25-T01 to E25-T04, RULE-25-01 to RULE-25-03 and CLAIM-25-01.

## What was checked

- [auth.md, section 2](../../../../docs/auth.md#2-the-first-build-no-account).
- The keychain and recovery-key rows of [foundation 11](../../../../docs/foundation.md#11-deferred), and question 7 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner).
- [First slice](../../../../docs/design.md#first-slice) in design 10.

## What was found

| Part | What the docs say |
|---|---|
| Vault key | A random vault key in the macOS Keychain (`security-framework`). The keychain signer is budgeted at 300-500 lines. |
| Lock | An optional Touch ID or device-password lock, through the keychain's access flags: about 50-150 lines. |
| Recovery key | Shown once, wrapping the vault key: about 150-300 lines, with `chacha20poly1305`. Add `argon2` only if a passphrase is offered. |
| Screens | Lock and recovery screens, about 50-100 lines of JavaScript. |
| Question 7 | A recovery key shown once cannot re-wrap each new key. Default: seal each new key-file key to a recovery public key (X25519, then XChaCha20-Poly1305), so a rotation never needs the recovery secret. F5.5 builds it with `x25519-dalek` 3.0.0. |
| Ready in the foundation | `KeyStore` and `Signer` seams, `MemKeyStore`, `keys.recovery` and `restore`. |

## Consequence

auth.md has the recovery key wrap the vault key, while question 7's default seals each new key-file key to the recovery public key, which F5.5 builds. This epic follows the default, as the foundation does, unless the owner changes question 7. Whether to offer a passphrase, and so `argon2`, is the owner's open item at [E25-T03](../tickets/E25-T03-recovery-screens.md).
