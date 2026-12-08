# E27-T01 · Show the timeline and the record view

## Summary

**Role** engineer. **Target** the viewer's timeline and record view, with siblings, why and what would overturn it, in the app. **Depends on** [E23-T99](../../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E22-T99](../../epic-22-security-and-platform/tickets/E22-T99-finalise.md); inside this plan it is a root task (`no-deps-timeline-and-record-view`).

## Tasks

1. Show the timeline of records in log order, from the `session` and `history` views.
2. Show a record with its why and what would overturn it, rendered from `why` tokens through the fixed template, with no content in reasons.
3. Show the record's siblings.
4. Render record text with E22-T04's settings, so hostile markdown runs no script and loads nothing.
5. Keep every code a decimal string in the viewer's JavaScript, and test the 194-bit code.

## Acceptance criteria

- [ ] RULE-27-02, RULE-27-03 and RULE-27-04. Why tokens, string codes, inert markdown.
- [ ] RULE-27-04. E22-T04's hostile cases render inert in the viewer.
- [ ] RULE-27-03. The 194-bit code survives the viewer's JavaScript unchanged.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-app
```

Open E22-T04's cases in the viewer with a network log running, and record the outcomes. Then `HENCE_AGENT=engineer hence task complete timeline-and-record-view development/epics/epic-27-viewer/epic-27-viewer.spl --agent engineer`.

## Notes

[First slice](../../../../docs/design.md#first-slice) in design 10, and the Viewer row of [foundation 11](../../../../docs/foundation.md#11-deferred).

`why` tokens and the views are F9.2's and F9.3's ([E15-T03](../../epic-15-recall-in-full/tickets/E15-T03-get-brief-and-two-clients.md), [E15-T04](../../epic-15-recall-in-full/tickets/E15-T04-views.md)). The renderer settings are [E22-T04](../../epic-22-security-and-platform/tickets/E22-T04-hostile-markdown.md)'s.

"Codes and walks" in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes): the 194-bit code round-trips as a decimal string through the viewer's JavaScript.

## Result

Pending. Ticket verification not run.
