# E35-T03 · Link the desktop app and its vault

## Summary

**Role** engineer. **Target** the desktop link, sessions and vault linking. **Depends on** [E35-T02](E35-T02-account-service.md).

## Tasks

1. Run sign-in in the system browser, with OAuth, PKCE and a loopback redirect, and keep no client secret in the app.
2. Mint sessions in-process from proof, in `__Host-` cookies that are always `Secure` and never readable by scripts.
3. Rotate refresh tokens, revoke a whole family when an old one is reused, and revoke on the server at logout.
4. Ask for a fresh sign-in before exporting keys or erasing.
5. Link a vault to its DID by signing a server challenge with its keychain key, while signed in.

## Acceptance criteria

- [ ] RULE-35-03. Sign-in runs in the system browser with OAuth PKCE and a loopback redirect, sessions follow auth.md section 3, and a vault links to its DID by signing a server challenge.
- [ ] RULE-35-03. A search of the app build finds no client secret.
- [ ] Adding a method needs a signed-in session and a fresh sign-in, never an email match.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete desktop-link-and-sessions development/epics/epic-35-accounts-release-one/epic-35-accounts-release-one.spl --agent engineer
```

## Notes

[auth.md, release 1](../../../../docs/auth.md#release-1-password-one-time-code-recovery-codes): the desktop link and sessions. [Section 1](../../../../docs/auth.md#1-who-a-person-is): vaults link by signed challenge.

The keychain key is the one [E25-T01](../../epic-25-keys-and-signing/tickets/E25-T01-keychain-store.md) stores.

## Result

Pending. Scope to refine before starting.
