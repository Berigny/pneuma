# E35-T02 · Build release 1 of the account service

## Summary

**Role** engineer. **Target** release 1 of the account service, as auth.md section 3 describes it. **Depends on** [E35-T01](E35-T01-build-or-buy.md), and it waits for `account-service-approved`.

## Tasks

1. Mint the DID at random at sign-up, and keep one table mapping each method's stable subject to it.
2. Add passwords: at least 8 characters while a second factor is required, no composition rules, 64 or more allowed, a breached-password check, and Argon2id at 19 MiB, 2 passes and 1 lane.
3. Add one-time codes: a 30-second step, one step of drift, each code used once, and the seed encrypted at rest.
4. Add recovery codes, shown once and stored hashed. A password reset still asks for the second factor.
5. Throttle sign-in, with the same work for unknown users as for known ones.
6. Refuse with 503 and `Retry-After` when a check cannot run, and let an admin listed in server config in.

## Acceptance criteria

- [ ] RULE-35-02 and RULE-35-04. Passwords, one-time codes, recovery codes and throttling follow auth.md section 3, and a DID is minted at random with one table mapping each method's stable subject to it.
- [ ] RULE-35-02. No DID is derived from an email or a hash of a name, and a case shows a changed email keeps the DID.
- [ ] RULE-35-04. A case makes the store fail and gets 503 with `Retry-After`, never 200 or 403.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete account-service development/epics/epic-35-accounts-release-one/epic-35-accounts-release-one.spl --agent engineer
```

## Notes

[auth.md, section 1](../../../../docs/auth.md#1-who-a-person-is) and [release 1](../../../../docs/auth.md#release-1-password-one-time-code-recovery-codes).

This ticket waits for `account-service-approved`, which a reviewer asserts once the owner's choice from [E35-T01](E35-T01-build-or-buy.md) is recorded.

## Result

Pending. Scope to refine before starting.
