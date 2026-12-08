# E32-T02 · Write a Markdown mirror

## Summary

**Role** engineer. **Target** a Markdown mirror written from the vault, joined to erasure and the canary. **Depends on** [E29-T99](../../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md); inside this plan it is a root task (`no-deps-markdown-mirror`).

## Tasks

1. Refine the scope with the owner: the mirror's layout and where it is written.
2. Write the mirror from the vault, one file per record or as the owner chooses.
3. Add the mirror to the erasure steps, so erasing a record removes its mirror copy, and to the tombstone's list of what remains.
4. Run the erasure canary and the content canary over the mirror.

## Acceptance criteria

- [ ] RULE-32-03. The mirror is written from the vault, and erasing a record removes its mirror copy, with the canary covering it.
- [ ] RULE-32-03. A case erases a record and finds no trace of it in the mirror.
- [ ] The mirror holds no secret the screen redacted.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete markdown-mirror development/epics/epic-32-windows-linux-and-mirror/epic-32-windows-linux-and-mirror.spl --agent engineer
```

## Notes

[Design 6, writing](../../../../docs/design.md#writing) lists what erasure removes and rebuilds.

The erasure steps and canary are in [E08-T02](../../epic-08-erasure-and-recovery/tickets/E08-T02-erasure-steps.md) and [E08-T03](../../epic-08-erasure-and-recovery/tickets/E08-T03-erasure-canary.md), and the content canary in [E17-T02](../../epic-17-freeze-and-hardening/tickets/E17-T02-content-canary.md).

CLAIM-32-01 is reviewed against this ticket's cases.

## Result

Pending. Scope to refine before starting.
