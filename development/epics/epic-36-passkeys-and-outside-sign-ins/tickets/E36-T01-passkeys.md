# E36-T01 · Add passkeys

## Summary

**Role** engineer. **Target** passkeys with `webauthn-rs`, as release 2 of the account service. **Depends on** [E35-T99](../../epic-35-accounts-release-one/tickets/E35-T99-finalise.md); inside this plan it is a root task (`no-deps-passkeys`).

## Tasks

1. Add passkeys as a second factor, enrolled only from the account's own fresh session or a one-time enrolment token.
2. Then allow signing in with a passkey without a password.
3. Run passkey ceremonies in the system browser, not in an app web view.
4. Run the ten rule tests with passkeys in use.

## Acceptance criteria

- [ ] RULE-36-01. `webauthn-rs` passkeys work first as a second factor, then for signing in without a password.
- [ ] RULE-36-01. A valid credential id without a fresh signature gives no session, and enrolling without a fresh session binds nothing.
- [ ] Every rule test of [E35-T04](../../epic-35-accounts-release-one/tickets/E35-T04-account-rule-tests.md) still passes.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete passkeys development/epics/epic-36-passkeys-and-outside-sign-ins/epic-36-passkeys-and-outside-sign-ins.spl --agent engineer
```

## Notes

[auth.md, release 2](../../../../docs/auth.md#release-2-passkeys): NIST asks for a phishing-resistant option at AAL2, so release 2 follows release 1 closely.

## Result

Pending. Scope to refine before starting.
