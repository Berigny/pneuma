# E27-T04 · Show the last idle-pass run report

## Summary

**Role** engineer. **Target** the last idle-pass run report, shown with no content. **Depends on** [E27-T01](E27-T01-timeline-and-record-view.md).

## Tasks

1. Show the last idle-pass run's report: started, stopped with its reason, or finished, with counts.
2. Show ids, counts and `why` tokens only, never record text.
3. Test the report view on a synthetic vault after a stopped run and a finished run.

## Acceptance criteria

- [ ] RULE-27-02. No content in the report.
- [ ] RULE-27-02. A stopped run shows its reason and what was left.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-app
```

Then `HENCE_AGENT=engineer hence task complete run-report development/epics/epic-27-viewer/epic-27-viewer.spl --agent engineer`.

## Notes

[First slice](../../../../docs/design.md#first-slice) in design 10, and the Viewer row of [foundation 11](../../../../docs/foundation.md#11-deferred): run reports are ready.

The run events are F10.1's ([E16-T01](../../epic-16-idle-pass-and-verifier/tickets/E16-T01-idle-pass.md)).

## Result

Pending. Ticket verification not run.
