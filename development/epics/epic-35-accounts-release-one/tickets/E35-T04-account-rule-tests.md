# E35-T04 · Test every account rule

## Summary

**Role** engineer. **Target** the ten tests of auth.md section 5, each against its rule. **Depends on** [E35-T03](E35-T03-desktop-link-and-sessions.md).

## Tasks

1. Write each of the ten tests of auth.md section 5 against the service.
2. For each test, remove or break its rule and check that the test fails.
3. Record each test, the rule it holds and the broken form that made it fail.

## Acceptance criteria

- [ ] RULE-35-01. Each of auth.md section 5's ten tests fails when its rule is broken and passes on the service.
- [ ] No route or tool gains a wallet, credential-offer, DID-choice or delegated-binding entry.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete account-rule-tests development/epics/epic-35-accounts-release-one/epic-35-accounts-release-one.spl --agent engineer
```

## Notes

[auth.md, section 5](../../../../docs/auth.md#5-rules-from-the-first-line-each-a-test) lists the tests. [AGENTS.md](../../../../AGENTS.md#accounts-when-they-arrive) lists the rules.

CLAIM-35-01 is reviewed against this ticket's results.

## Result

Pending. Scope to refine before starting.
