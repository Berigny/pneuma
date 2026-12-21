# Epic 47 · Long-lived assistant eval

Measure whether the vault can serve as a long-lived assistant's memory, against simple baselines, on a seeded synthetic person over simulated years, before any design change is proposed.

**Priority** From the [second audit's disposition](../../roadmap.md#0-priority-work-from-the-second-audit), planned 2026-12-21. Its decision tickets need the owner. A declined decision withdraws the tickets that wait on it, by its entry in `docs/decisions.md`.

**Entry** E47-T01 can start now. E47-T03 runs on the foundation as it stands and labels what is missing. E47-T04 waits for E15 and E16, so the full run measures the recall and decay the design specifies.

**Exit check** A report answers each question of the [proposal](../../../docs/proposed-assistant-eval.md) with numbers for the vault and each baseline, at a named revision, from a seed anyone can rerun. Every confirmed gap has its smallest synthetic case.

**Handoff** Give E52-T01 the first run's findings and E52-T07 the harness. Give the owner the full report and its options.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E47-T01 · Generate a synthetic person over simulated years, with its key](tickets/E47-T01-synthetic-person.md) | engineer | none |
| [E47-T02 · Run the probes against the vault and three baselines](tickets/E47-T02-eval-harness.md) | engineer | E47-T01 |
| [E47-T03 · Run the eval on the foundation as it stands](tickets/E47-T03-first-run.md) | engineer | E47-T02 |
| [E47-T04 · Run the eval over five simulated years](tickets/E47-T04-full-run.md) | engineer | E47-T03, E15-T99 accepted, E16-T99 accepted |
| [E47-T05 · Report findings and options to the owner](tickets/E47-T05-eval-findings.md) | engineer | E47-T04 |
| [E47-T99 · Finalise and hand off](tickets/E47-T99-finalise.md) | reviewer | E47-T01, E47-T02, E47-T03, E47-T04, E47-T05 |

## Review

A result cannot be reproduced from its seed and revision, a key was derived from the system under test, or a baseline was given less of the person's history than the vault. If demonstrated, assert `eval-not-reproducible`. Clear the finding only after a verified repair. Follow [initiation](../../INITIATION.md) for evidence and completion.

[Contract](epic-47.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-47-assistant-eval.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
