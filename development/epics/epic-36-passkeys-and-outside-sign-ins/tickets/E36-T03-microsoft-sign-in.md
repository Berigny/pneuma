# E36-T03 · Add Microsoft sign-in

## Summary

**Role** engineer. **Target** Microsoft sign-in through `/common`, linked to the DID by `tid` and `oid`. **Depends on** [E36-T02](E36-T02-google-sign-in.md).

## Tasks

1. Add Microsoft sign-in through the `/common` endpoint, for personal and work accounts.
2. Check each token's issuer against its own tenant, and map `tid` and `oid` to the DID, with the `profile` scope.
3. Reuse the kept OIDC checks and their tests from E36-T02.
4. Record which test tenants need admin consent.

## Acceptance criteria

- [ ] RULE-36-02. Microsoft sign-in through /common checks each token's issuer against its own tenant and maps tid and oid to the DID.
- [ ] RULE-36-02. A token whose issuer does not match its tenant is refused, and removing that check fails its test.
- [ ] Every rule test of [E35-T04](../../epic-35-accounts-release-one/tickets/E35-T04-account-rule-tests.md) still passes.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete microsoft-sign-in development/epics/epic-36-passkeys-and-outside-sign-ins/epic-36-passkeys-and-outside-sign-ins.spl --agent engineer
```

## Notes

[auth.md, then outside sign-ins](../../../../docs/auth.md#then-outside-sign-ins) and [section 1](../../../../docs/auth.md#1-who-a-person-is): `tid` and `oid` do not change.

CLAIM-36-01 is reviewed against the kept checks' tests here and in [E36-T02](E36-T02-google-sign-in.md).

## Result

Pending. Scope to refine before starting.
