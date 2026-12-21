# Epic 44 · Replay and evidence admission

Resolve the audit findings that can change the meaning or recoverability of an existing record before Gate D.

**Entry** Start E44-T01 through E44-T04 independently. The reviewer must accept both E16-T99 and E21-T99 before finalisation.

**Exit check** Review the counting choice, default decay, quote settings, taint and abstention order with the owner. Cite the recorded choices or existing decisions. A behaviour change requires a separate approved implementation and a replay comparison before handoff. E16 supplies final verification and E21 supplies labelled limits.

**Handoff** Give E17-T01 the reviewed findings and exact revision. Recheck on any new evidence of the failure below.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E44-T01 · Reconcile the design and versioned readers](tickets/E44-T01-format-inventory.md) | engineer | an independent comparison on the current synthetic baseline |
| [E44-T02 · Prove recovery across each write boundary](tickets/E44-T02-recovery-cuts.md) | engineer | an independent comparison on the current synthetic baseline |
| [E44-T03 · Compare incremental state with a fresh recount](tickets/E44-T03-fold-equivalence.md) | engineer | an independent comparison on the current synthetic baseline |
| [E44-T04 · Check rule conflicts and evidence admission](tickets/E44-T04-admission-cases.md) | engineer | an independent comparison on the current synthetic baseline |
| [E44-T05 · Measure promotion and decay before choosing a rule](tickets/E44-T05-counting-replay.md) | engineer | E44-T03 |
| [E44-T06 · Reconcile all seventeen audit examples](tickets/E44-T06-vector-crosswalk.md) | engineer | E44-T01, E44-T04, E44-T05 |
| [E44-T99 · Finalise and hand off](tickets/E44-T99-finalise.md) | reviewer | E44-T01, E44-T02, E44-T03, E44-T04, E44-T05, E44-T06, E16-T99 accepted, E21-T99 accepted |

## Review

A record changes meaning on replay, an unsupported source is admitted, or a required audit example has no reproducible disposition. If demonstrated, assert `replay-or-admission-differs`. Clear the finding only after a verified repair. Follow [initiation](../../INITIATION.md) for evidence and completion.

[Contract](epic-44.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-44-replay-and-admission.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
