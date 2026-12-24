# Epic 58 · Memory checks across capture, recall and evidence

Reproduce the four findings from the audit review on scripted data in throwaway projects. Keep measured client behaviour, test expectations and future release conditions distinct.

**Entry** Four independent engineering tickets use the interfaces at `c7c088c` and their synthetic fixtures. Run E44-T06 separately on a branch with E44-T05 completed.

**Exit check** Each finding can be replayed from a named test at a pinned revision, including its failure cases and exclusions.

**Handoff** E24 and E49 take the retry fixture. E14, E24 and E47 take the source cases. E52 takes the fact cases. E44, E55, E56 and E57 take their own example and conflict checks.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E58-T01 · Retry a completed turn and keep deliberate repeats](tickets/E58-T01-capture-custody.md) | engineer | none |
| [E58-T02 · Trace observed and missing tool history to the reader](tickets/E58-T02-taint-paths.md) | engineer | none |
| [E58-T03 · Check what a cited fact says and when it applies](tickets/E58-T03-fact-support.md) | engineer | none |
| [E58-T04 · Reconcile the later examples and name the pair conflict](tickets/E58-T04-audit-and-conflict.md) | engineer | none |
| [E58-T99 · Review the evidence and hand off the cases](tickets/E58-T99-finalise.md) | reviewer | E58-T01, E58-T02, E58-T03, E58-T04 |

## Review

[Independent review](findings/99-review.md) · [Earlier audit cases](../epic-44-replay-and-admission/findings/03-cases.md) · [Later audit cases](findings/04-audit.md) · [Scripted trial](findings/01-capture.md)

A repeated delivery adds an extra turn, a deliberate repeat is lost, or a handoff treats missing provenance, an unsupported fact or an unchecked case as confirmed. If demonstrated at review, assert `memory-check-failed`. Clear it only after verifying the repair at its pin.

[Contract](epic-58.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-58-memory-checks.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
