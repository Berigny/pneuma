# E33-T03 · Test and add hints to models

## Summary

**Role** engineer. **Target** a test of whether models use hints on what to try next, and the hints if they do. **Depends on** [E33-T99](E33-T99-finalise.md), and it waits for `stretch-model-hints-selected`. **Stretch.**

## Tasks

1. Write the test: scripted synthetic chats with and without hints, and a measure of whether models act on them.
2. Run it and record the result.
3. If models use the hints, ship them as advice only, never as a gate. Otherwise record why they do not ship.

## Acceptance criteria

- [ ] RULE-33-03. A test shows whether models use hints on what to try next, and hints ship only if they do.
- [ ] No rule reads a hint, and no write waits for one.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete model-hints development/epics/epic-33-links-hints-and-recalibration/epic-33-links-hints-and-recalibration.spl --agent engineer
```

## Notes

[Design 9, what it decides](../../../../docs/design.md#what-it-decides): hints wait for phase 2 and a test showing models use them, and are never a gate.

This is a stretch task. A reviewer asserts `stretch-model-hints-selected` only after the owner selects it.

## Result

Stretch pending selection. Verification has not run.
