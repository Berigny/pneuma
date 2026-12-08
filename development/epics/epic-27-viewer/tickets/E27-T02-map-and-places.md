# E27-T02 · Show the map and change places

## Summary

**Role** engineer. **Target** the map of open categories, and place changes for one or several records, also entries included. **Depends on** [E27-T01](E27-T01-timeline-and-record-view.md).

## Tasks

1. Show the open categories, with codes as decimal strings, and the closed pairs and trios with their uncovered counts.
2. Show unmet pair counts per closed pair or trio, and record which call the viewer reads them through.
3. Let the person move or correct a place for one or several records, and set also entries.
4. Write each change as one place claim per record, decided by the place set.
5. Check that a place change leaves the turn's bytes unchanged.

## Acceptance criteria

- [ ] RULE-27-01. Place changes only, one event per record.
- [ ] RULE-27-01. A place correction leaves the turn's bytes and hash unchanged.
- [ ] RULE-27-03. Codes on the map are decimal strings.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-app
cargo test --locked -p pneuma-place -p pneuma-decide
```

Then `HENCE_AGENT=engineer hence task complete map-and-places development/epics/epic-27-viewer/epic-27-viewer.spl --agent engineer`.

## Notes

[Categories and primes](../../../../docs/design.md#3-categories-and-primes) in design 3, and [First slice](../../../../docs/design.md#first-slice) in design 10.

`places` returns no unmet or uncovered counts ([E15-T04](../../epic-15-recall-in-full/tickets/E15-T04-views.md)). `pneuma-place` computes both, and the idle pass keeps them current ([E16-T01](../../epic-16-idle-pass-and-verifier/tickets/E16-T01-idle-pass.md)). Which call the viewer reads them through is not set in the docs ([finding 01](../findings/01-viewer-scope.md)).

MVP (j), place corrections leave turns untouched, runs on the real app in Epic 29.

## Result

Pending. Ticket verification not run.
