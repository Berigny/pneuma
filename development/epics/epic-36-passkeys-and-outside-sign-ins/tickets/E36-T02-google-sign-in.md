# E36-T02 · Add Google sign-in

## Summary

**Role** engineer. **Target** Google sign-in, linked to the DID by issuer and `sub`. **Depends on** [E36-T01](E36-T01-passkeys.md).

## Tasks

1. Confirm the order of outside sign-ins with the owner, and choose the OIDC client crate.
2. Add Google sign-in with the code exchanged on the server, and map issuer and `sub` to the DID.
3. Add each kept OIDC check, with one test per check that fails when the check is removed.
4. Link Google to an existing account only from a signed-in session and a fresh sign-in, never by email.

## Acceptance criteria

- [ ] RULE-36-02. Google sign-in maps issuer and sub to the DID, with every kept OIDC check tested.
- [ ] RULE-36-01. An unknown Google user gets a new ordinary account or a refusal, never a privileged identity.
- [ ] No optional MFA claim from the provider is relied on.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete google-sign-in development/epics/epic-36-passkeys-and-outside-sign-ins/epic-36-passkeys-and-outside-sign-ins.spl --agent engineer
```

## Notes

[auth.md, then outside sign-ins](../../../../docs/auth.md#then-outside-sign-ins) lists the kept checks: the code flow with PKCE, with state and nonce in a signed 10-minute cookie; RS256 only; keys from the issuer's own list, refetched at most once a minute; issuer, audience, expiry and nonce checked; a transport that reaches one host over https, follows no redirects and caps size and time; settings that fail closed; and logs with reason codes only.

[auth.md, section 1](../../../../docs/auth.md#1-who-a-person-is): never the email, never a hash of a name.

## Result

Pending. Scope to refine before starting.
