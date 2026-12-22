# Epic 49 · Capture-card reliability

Raise the capture card's single-capture rate towards the design's 95% by making repeated calls harmless and catching answers that miss the card, measured in each host.

**Priority** From the [second audit's disposition](../../roadmap.md#0-priority-work-from-the-second-audit), planned 2026-12-21. Its decision tickets need the owner. A declined decision withdraws the tickets that wait on it, by its entry in `docs/decisions.md`.

**Entry** E49-T01 is the owner's decision on what the 95% measures once repeats fold. E49-T02 and E49-T03 follow it. The Desktop rerun in E49-T04 needs the owner's Mac.

**Exit check** The host report gives the original pre-call rate, the rate selected in E49-T01 and the completed-reply rate where observed, with one-sided 95% lower bounds for measured rates and the missing observations by host.

**Handoff** Give E19-T05 the rate per host and E26 the fold and the check as tested designs.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E49-T01 · Decide what the 95% measures when repeats fold](tickets/E49-T01-fold-decision.md) | reviewer | none |
| [E49-T02 · Fold repeated calls in the probe and replay the recorded eval](tickets/E49-T02-fold-repeats.md) | engineer | E49-T01 |
| [E49-T03 · Check after each turn that one capture landed](tickets/E49-T03-post-turn-check.md) | engineer | E49-T01 |
| [E49-T04 · Rerun the restatement eval in each host](tickets/E49-T04-host-rerun.md) | engineer | E49-T02, E49-T03 |
| [E49-T99 · Finalise and hand off](tickets/E49-T99-finalise.md) | reviewer | E49-T01, E49-T02, E49-T03, E49-T04 |

## Review

A fold merges two different answers, drops a turn's only capture, or the post-turn check writes a capture the person did not see. If demonstrated, assert `capture-fold-loses-answer`. Clear the finding only after a verified repair. Follow [initiation](../../INITIATION.md) for evidence and completion.

[Contract](epic-49.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-49-capture-card-reliability.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
