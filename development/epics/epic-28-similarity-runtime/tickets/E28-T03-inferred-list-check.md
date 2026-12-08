# E28-T03 · Check inferred lists with the real model

## Summary

**Role** engineer. **Target** MVP (r) and (o) checked with the real model on the Mac. **Depends on** [E28-T02](E28-T02-floor-step-and-index.md).

## Tasks

1. Run the same recall twice on one Mac with the same index and model, and compare the inferred lists.
2. Repeat after an app restart, and after rebuilding the index from the same log.
3. Check that the runs change no record, place or grade.
4. Record the lists by record id and hundredths, never text.

## Acceptance criteria

- [ ] RULE-28-03. MVP (r) and (o) with the real model.
- [ ] RULE-28-03. Two runs, a restart and a rebuild give identical lists.
- [ ] RULE-28-02. The state after the runs equals the state before.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked --release -p pneuma-recall
```

Record the compared lists by id. Then `HENCE_AGENT=engineer hence task complete inferred-list-check development/epics/epic-28-similarity-runtime/epic-28-similarity-runtime.spl --agent engineer`.

## Notes

[MVP checks](../../../../docs/design.md#mvp-checks) (r) and (o) in design 10. Foundation 8.2 shows (r) with the test model only.

MVP (r) on the real app is run again in [E29-T04](../../epic-29-first-slice-acceptance/tickets/E29-T04-real-model-check.md).

## Result

Pending. Ticket verification not run.
