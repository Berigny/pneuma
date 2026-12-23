# Epic 56 · A stable order of terms and finer saturation counts

Give the category experiments two bounded candidate orders of terms, a rule for terms first seen inside a measuring window that moves no existing branch, and saturation counts at each level of a place, as reference code and synthetic runs only.

**Priority** From the [third audit's disposition](../../roadmap.md#0b-work-from-the-third-audit), planned 2026-12-23. It changes no shipped rule, order or format.

**Entry** All three tickets can start now, as Python reference code over synthetic records. Nothing here enters design section 8 or a rule version: E46-T03 still makes the comparison and E30-T06 builds the order it recommends.

**Exit check** Each candidate order and the window rule has a reference, a stated limit, a failure case and a rerunnable synthetic run that E46-T03 can take as its inputs.

**Handoff** Give E46-T03 the two candidates, the window rule and their failure cases, and E30-T06 the checker for a change of order inside a window.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E56-T01 · Write two bounded candidate orders of terms](tickets/E56-T01-bounded-orders.md) | engineer | none |
| [E56-T02 · Put terms first seen inside a window after every ranked term](tickets/E56-T02-window-rule.md) | engineer | E56-T01 |
| [E56-T03 · Count saturation at each level of a place](tickets/E56-T03-level-counts.md) | engineer | none |
| [E56-T99 · Finalise and hand off](tickets/E56-T99-finalise.md) | reviewer | E56-T01, E56-T02, E56-T03 |

## Review

A candidate order maps a term to a prime, uses a float or a seed, passes its stated limit, depends on the order records or terms arrive in, or an extension inside a window moves a record between existing branches. If demonstrated, assert `order-breaks-its-limits`. Clear the finding only after a verified repair. Follow [initiation](../../INITIATION.md) for evidence and completion.

[Contract](epic-56.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-56-term-order-and-saturation.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
