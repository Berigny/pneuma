# E34-T04 · Add the model's own node judgement

## Summary

**Role** engineer. **Target** the model's own node judgement, off unless the person turns it on. **Depends on** [E34-T99](E34-T99-finalise.md), and it waits for `stretch-node-judgement-selected`. **Stretch.**

## Tasks

1. Write walks that use the read path, under R5 to R8, kept for this use.
2. Add the setting, off by default, that only the person can turn on.
3. Check that the walks are lawful or refused with a reason, and that turning the setting off stops them.

## Acceptance criteria

- [ ] RULE-34-03. The model's own node judgement uses the read-path movement rules and stays off unless the person turns it on.
- [ ] Every walk is lawful or refused with a reason, with no self-loops and dictionary primes only.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete node-judgement development/epics/epic-34-kinds/epic-34-kinds.spl --agent engineer
```

## Notes

[Design 4](../../../../docs/design.md#4-movement-rules) keeps R5 to R8 for later walks such as this. [Design 12, decided](../../../../docs/design.md#decided): off, optional in phase 3.

This is a stretch task. A reviewer asserts `stretch-node-judgement-selected` only after the owner selects it.

## Result

Stretch pending selection. Verification has not run.
