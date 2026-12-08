# Epic 27 · Viewer

**Status** Planned. Starts after acceptance of [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E22-T99](../epic-22-security-and-platform/tickets/E22-T99-finalise.md). Nothing has started.

Build the viewer: timeline, record view with its why and overturn conditions, siblings, map, place changes, retraction, erasure, export and the last idle-pass run report.

**Exit check** The viewer shows the timeline, each record's why and what would overturn it, siblings and the map, and makes only place claims, retractions, erasure and export.

**Entry** Accept [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E22-T99](../epic-22-security-and-platform/tickets/E22-T99-finalise.md), and assert both handoffs in this plan. E27-T01 is the root task inside it.

**Handoff** Provide the viewer: the timeline, the record view with its why and what would overturn it, siblings, the map with place changes, retraction, erasure, export and the last idle-pass run report, and the ticket Results at the checked revision to Epic 29. Continue with [Epic 29](../epic-29-first-slice-acceptance/README.md) after review.

## Demo

Correct a place in the viewer: the record's history shows the event and the turn's bytes are unchanged.

1. Open a synthetic record in the viewer. Its why and what would overturn it show from `why` tokens.
2. Move it to another open category on the map.
3. Its history shows one place event, naming its rule set and version.
4. The turn's bytes and hash are unchanged.

## Reuse from earlier work

| Earlier work | What Epic 27 reuses |
|---|---|
| [E15-T03](../epic-15-recall-in-full/tickets/E15-T03-get-brief-and-two-clients.md) and [E15-T04](../epic-15-recall-in-full/tickets/E15-T04-views.md) | `get`, `why` tokens through one template, and the `lineage`, `history`, `places` and `session` views. |
| [E22-T04](../epic-22-security-and-platform/tickets/E22-T04-hostile-markdown.md) | The hostile cases and the renderer settings that kept them inert. |
| [E08-T02](../epic-08-erasure-and-recovery/tickets/E08-T02-erasure-steps.md) and [E08-T04](../epic-08-erasure-and-recovery/tickets/E08-T04-checkpoint-and-export.md) | Erasure with its tombstone and remains list, and offline export. |
| [E16-T01](../epic-16-idle-pass-and-verifier/tickets/E16-T01-idle-pass.md) | Each idle-pass run's report, and the uncovered counts the pass updates. |
| [E05-T01](../epic-05-rule-sets/tickets/E05-T01-decide-reference-and-place-set.md) | The place set, which decides a person's place claim, also entries included. |

## Planning artifacts

- [Contract](epic-27.contract.yaml)
- [Hence SPL plan](epic-27-viewer.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E27-T01 · Show the timeline and the record view](tickets/E27-T01-timeline-and-record-view.md) | engineer | [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E22-T99](../epic-22-security-and-platform/tickets/E22-T99-finalise.md) | Planned |
| [E27-T02 · Show the map and change places](tickets/E27-T02-map-and-places.md) | engineer | [E27-T01](tickets/E27-T01-timeline-and-record-view.md) | Planned |
| [E27-T03 · Retract, erase and export](tickets/E27-T03-retract-erase-export.md) | engineer | [E27-T01](tickets/E27-T01-timeline-and-record-view.md) | Planned |
| [E27-T04 · Show the last idle-pass run report](tickets/E27-T04-run-report.md) | engineer | [E27-T01](tickets/E27-T01-timeline-and-record-view.md) | Planned |
| [E27-T99 · Finalise and hand off](tickets/E27-T99-finalise.md) | reviewer | [E27-T02](tickets/E27-T02-map-and-places.md), [E27-T03](tickets/E27-T03-retract-erase-export.md) and [E27-T04](tickets/E27-T04-run-report.md) | Planned |

Handoffs are whole-epic. The timeline and record view come first; the map, the write actions and the run report build on them side by side.
