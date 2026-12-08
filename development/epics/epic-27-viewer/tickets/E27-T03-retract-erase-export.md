# E27-T03 · Retract, erase and export

## Summary

**Role** engineer. **Target** retraction of a supersession or contradiction, erasure of a record and export of the vault, from the viewer. **Depends on** [E27-T01](E27-T01-timeline-and-record-view.md).

## Tasks

1. Let the person retract a supersession or a contradiction, as an event through the foundation.
2. Let the person erase a record, with a confirmation, through the erasure call.
3. Let the person export the vault, which verifies offline.
4. List every viewer action, and add a test that fails if any action writes anything but a place claim, a retraction or an erasure.

## Acceptance criteria

- [ ] RULE-27-01. No other viewer action writes.
- [ ] RULE-27-01. Erasure leaves only listed traces, and the export verifies offline.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-app
cargo test --locked -p pneuma-vault
```

Then `HENCE_AGENT=engineer hence task complete retract-erase-export development/epics/epic-27-viewer/epic-27-viewer.spl --agent engineer`.

## Notes

[First slice](../../../../docs/design.md#first-slice) in design 10: retract a supersession or contradiction, erase, export.

Erasure and export are F5's ([E08-T02](../../epic-08-erasure-and-recovery/tickets/E08-T02-erasure-steps.md), [E08-T04](../../epic-08-erasure-and-recovery/tickets/E08-T04-checkpoint-and-export.md)), and place claims, moves and retractions F8.3's ([E14-T05](../../epic-14-capture-and-verified-use/tickets/E14-T05-model-written-records.md)).

## Result

Pending. Ticket verification not run.
