# Epic 46 · Category experiments after the review

Compare category policies before phase 2 implementation, retaining the existing rules until a change has evidence and authority.

**Entry** Accept E45-T99 before any experiment. Study votes, topology and branches independently. The options report needs all three.

**Exit check** Deliver the comparative report and explicit counterexamples. Record what needs an owner choice or later calibration. The existing rule may remain when evidence is insufficient, with unsafe automatic actions disabled. E29 acceptance remains independently required for E30.

**Handoff** Give E30-T01 the reviewed findings and exact revision. Recheck on any new evidence of the failure below.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E46-T01 · Test sparse votes and saturation before opening categories](tickets/E46-T01-probation-study.md) | engineer | E45-T99 accepted |
| [E46-T02 · Measure mixed-mode ranking without changing addresses](tickets/E46-T02-topology-study.md) | engineer | E45-T99 accepted |
| [E46-T03 · Compare branch quality, coverage and cost](tickets/E46-T03-branch-study.md) | engineer | E45-T99 accepted |
| [E46-T04 · Specify bounded growth and format choices](tickets/E46-T04-growth-options.md) | engineer | E46-T01, E46-T02, E46-T03 |
| [E46-T99 · Finalise and hand off](tickets/E46-T99-finalise.md) | reviewer | E46-T01, E46-T02, E46-T03, E46-T04 |

## Review

A candidate passes with no use, loses coverage without disclosure, changes existing addresses or cannot be replayed within budget. If demonstrated, assert `unsafe-category-recommendation`. Clear the finding only after a verified repair. Follow [initiation](../../INITIATION.md) for evidence and completion.

[Contract](epic-46.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-46-category-experiments.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
