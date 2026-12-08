# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · The first build keeps keys in the keychain with no account](01-first-build-keys.md) | Checked against the plan | E25-T01 to E25-T04 build what auth.md section 2 and foundation 11 leave for the app; the passphrase is the owner's open item. |

## Resolution order

1. Accept E23-T99 and assert the handoff. Assert the epic-22 handoff once Epic 22 is accepted.
2. Keep the vault key and signer in the keychain. [E25-T01](../tickets/E25-T01-keychain-store.md)
3. Add the optional lock. [E25-T02](../tickets/E25-T02-device-lock.md)
4. Place the recovery key and add the screens; the owner decides the passphrase. [E25-T03](../tickets/E25-T03-recovery-screens.md)
5. Sign the binary. [E25-T04](../tickets/E25-T04-signed-binary.md)
6. Review the claim and hand off. [E25-T99](../tickets/E25-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Whether to offer a recovery passphrase, which adds `argon2` | The owner | An entry in `docs/decisions.md` before E25-T03 closes |
