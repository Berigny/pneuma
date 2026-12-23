# Epic 55 · Place paths in order and a finer near

Number place paths so that a place and everything under it form one range, count the steps between two places, and test both as a place filter and a finer `near` order, changing no shipped recall order, tool result or record format without the owner's decision.

**Priority** From the [third audit's disposition](../../roadmap.md#0b-work-from-the-third-audit), planned 2026-12-23. Its decision tickets need the owner. A declined decision withdraws the tickets that wait on it, by its entry in `docs/decisions.md`.

**Entry** E55-T01, E55-T02 and E55-T03 can start now: each adds a pure function or a test and changes no result. The prototypes wait for the owner's decision in E55-T04 and for recall in full (E15), where `place` and `near` arrive.

**Exit check** Every pair of a place and a path agrees with the slot-by-slot answer, the comparison of the finer order on and off is in the owner's hands, and with the switch off recall returns what it returned before.

**Handoff** Give E15-T01 the path numbering and the measured filter, and the owner the comparison for a decision on recall's order under a new recall version.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E55-T01 · Number place paths so a place and all under it are one range](tickets/E55-T01-path-order.md) | engineer | none |
| [E55-T02 · Count the steps between two places](tickets/E55-T02-steps-between.md) | engineer | none |
| [E55-T03 · Write down what this arithmetic must not be used for](tickets/E55-T03-arithmetic-limits.md) | engineer | none |
| [E55-T04 · Decide whether recall may try a finer order and a spread notice](tickets/E55-T04-near-decision.md) | reviewer | E55-T01, E55-T02, E55-T03 |
| [E55-T05 · Prototype the range filter and the finer near](tickets/E55-T05-filter-and-order.md) | engineer | E55-T04, E15-T99 accepted |
| [E55-T06 · Report how far apart an inferred list's places lie](tickets/E55-T06-spread-notice.md) | engineer | E55-T04, E15-T99 accepted |
| [E55-T99 · Finalise and hand off](tickets/E55-T99-finalise.md) | reviewer | E55-T01, E55-T02, E55-T03, E55-T04, E55-T05, E55-T06 |

## Review

With the switch off a hit or its order changes, a range returns a record the slot-by-slot filter does not, the spread notice reaches a rule, a grade or an abstention, or a difference of record codes is used as a distance. If demonstrated, assert `shipped-order-changed`. Clear the finding only after a verified repair. Follow [initiation](../../INITIATION.md) for evidence and completion.

[Contract](epic-55.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-55-place-paths.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
