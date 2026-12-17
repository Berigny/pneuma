# Epic 25 · Keys, lock and signing

**Status** Planned. Starts after acceptance of [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md). Recovery screens and signing also wait for [E22-T99](../epic-22-security-and-platform/tickets/E22-T99-finalise.md). Nothing has started.

Keep the vault key and signer in the macOS Keychain, add the optional Touch ID or device-password lock through the keychain's access flags, place the recovery key with its screens, and sign the binary.

**Exit check** The vault key lives in the keychain behind the signer, the optional lock works, the recovery key is shown once and restores the vault, and the binary is signed.

**Entry** Accept [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and assert its handoff in this plan. E25-T03 and E25-T04 also need [E22-T99](../epic-22-security-and-platform/tickets/E22-T99-finalise.md), asserted as `epic-22-handoff-accepted`. E25-T01 is the root task inside it.

**Handoff** Provide the keychain key store and signer behind the `KeyStore` and `Signer` seams, the optional Touch ID or device-password lock, the recovery key in the keychain with its screens, the signed binary, the owner's passphrase decision and the ticket Results at the checked revision to Epic 29. Continue with [Epic 29](../epic-29-first-slice-acceptance/README.md) after review.

## Demo

Turn the lock on and open the vault with Touch ID, then restore the vault from the recovery key alone.

1. The person turns the lock on. The next use of the vault key asks for Touch ID or the device password.
2. The recovery screen shows the recovery key once.
3. After two erasures, a restore from the recovery key alone, into an empty key store, opens every surviving blob.
4. The shipped binary's signature verifies on a fresh Mac.

## Reuse from earlier work

| Earlier work | What Epic 25 reuses |
|---|---|
| [E22-T02](../epic-22-security-and-platform/tickets/E22-T02-signing-check.md) and [E22-T03](../epic-22-security-and-platform/tickets/E22-T03-keychain-restore.md) | The signing identity and set-up, the keychain signer probe, and restore from a keychain-held recovery key. |
| [E08-T06](../epic-08-erasure-and-recovery/tickets/E08-T06-recovery-key.md) | `keys.recovery` and `restore`, with question 7's default and `x25519-dalek` 3.0.0. |
| [E08-T01](../epic-08-erasure-and-recovery/tickets/E08-T01-key-file-rotation.md) | Key-file rotation through the `KeyStore` seam. |
| [E08-T04](../epic-08-erasure-and-recovery/tickets/E08-T04-checkpoint-and-export.md) | Checkpoints through the store's `Signer`. |
| [E23-T01](../epic-23-app-and-ingester/tickets/E23-T01-app-binary.md) | The app binary that holds the keys. |

## Planning artifacts

- [Contract](epic-25.contract.yaml)
- [Hence SPL plan](epic-25-keys-and-signing.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E25-T01 · Keep the vault key in the keychain](tickets/E25-T01-keychain-store.md) | engineer | [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) | Planned |
| [E25-T02 · Add the optional Touch ID or device-password lock](tickets/E25-T02-device-lock.md) | engineer | [E25-T01](tickets/E25-T01-keychain-store.md) | Planned |
| [E25-T03 · Place the recovery key and add its screens](tickets/E25-T03-recovery-screens.md) | engineer | [E25-T01](tickets/E25-T01-keychain-store.md) and [E22-T99](../epic-22-security-and-platform/tickets/E22-T99-finalise.md) | Planned |
| [E25-T04 · Sign the app binary](tickets/E25-T04-signed-binary.md) | engineer | [E25-T01](tickets/E25-T01-keychain-store.md) and [E22-T99](../epic-22-security-and-platform/tickets/E22-T99-finalise.md) | Planned |
| [E25-T99 · Finalise and hand off](tickets/E25-T99-finalise.md) | reviewer | [E25-T02](tickets/E25-T02-device-lock.md), [E25-T03](tickets/E25-T03-recovery-screens.md) and [E25-T04](tickets/E25-T04-signed-binary.md) | Planned |

Handoffs are whole-epic. The keychain store comes first; the lock, the recovery screens and signing build on it side by side.
