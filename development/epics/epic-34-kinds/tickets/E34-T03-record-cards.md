# E34-T03 · Add inline record cards

## Summary

**Role** engineer. **Target** inline record cards, as the owner confirms what they show. **Depends on** [E34-T01](E34-T01-kinds-dictionaries.md).

## Tasks

1. Agree with the owner what an inline card shows. This plan reads it as the grade, place and why of the record view.
2. Render the card from the record alone, with a kind shown by its path in its parent's dictionary.
3. Check that a card shows no content beyond the record.

## Acceptance criteria

- [ ] RULE-34-01. Inline record cards show a record's grade, place and why, with no content beyond the record.
- [ ] A record placed at a kind shows its path, never a display name in place of the address.
- [ ] Hostile record text renders inert, as in the viewer.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete record-cards development/epics/epic-34-kinds/epic-34-kinds.spl --agent engineer
```

## Notes

[Design 10, later phases](../../../../docs/design.md#later-phases) names inline record cards in phase 3 and gives no further detail.

The record view is in [E27-T01](../../epic-27-viewer/tickets/E27-T01-timeline-and-record-view.md). Hostile markdown was tested in [E22-T04](../../epic-22-security-and-platform/tickets/E22-T04-hostile-markdown.md).

## Result

Pending. Scope to refine before starting.
