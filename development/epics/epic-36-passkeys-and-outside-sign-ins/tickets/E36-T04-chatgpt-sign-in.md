# E36-T04 · Add ChatGPT sign-in

## Summary

**Role** engineer. **Target** ChatGPT sign-in, only if its conditions hold. **Depends on** [E36-T99](E36-T99-finalise.md), and it waits for `stretch-chatgpt-sign-in-selected`. **Stretch.**

## Tasks

1. Confirm that pneuma is open source or admitted to the trial.
2. Test whether `sub` stays the same across installs before anything else.
3. If it does, add the sign-in with the kept OIDC checks and the rule tests.

## Acceptance criteria

- [ ] RULE-36-03. If pneuma is open source or admitted to the trial, ChatGPT sign-in maps a sub shown to be stable across installs.
- [ ] RULE-36-03. No sign-in is offered that a provider's terms forbid, and no Claude sign-in exists.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete chatgpt-sign-in development/epics/epic-36-passkeys-and-outside-sign-ins/epic-36-passkeys-and-outside-sign-ins.spl --agent engineer
```

## Notes

[auth.md, then outside sign-ins](../../../../docs/auth.md#then-outside-sign-ins) gives the conditions. [Section 4](../../../../docs/auth.md#4-what-sign-in-with-claude-can-and-cannot-do) says why a Claude sign-in is not possible.

This is a stretch task. A reviewer asserts `stretch-chatgpt-sign-in-selected` only after the owner selects it.

## Result

Stretch pending selection. Verification has not run.
