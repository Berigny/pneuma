# Epic 51 · A first user sooner

Put a thin local build in front of a few people sooner, with plain provenance wording, and lighten process for code outside the trust core, each only by the owner's decision.

**Priority** From the [second audit's disposition](../../roadmap.md#0-priority-work-from-the-second-audit), planned 2026-12-21. Its decision tickets need the owner. A declined decision withdraws the tickets that wait on it, by its entry in `docs/decisions.md`.

**Entry** E51-T01 and E51-T05 are owner decisions and can start now. E51-T03 also needs E09's handoff, so the build meets Gate C.

**Exit check** Either the owner has declined an early trial, or a recorded trial has run with its scope, exclusions and second-week return; and the process split is decided either way.

**Handoff** Give E23, E24 and E27 the trial's findings and the plain wording. Give `development/INITIATION.md` and CI the process decision if it is approved.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E51-T01 · Decide whether a thin build goes to a few people early](tickets/E51-T01-trial-decision.md) | reviewer | none |
| [E51-T02 · Define plain provenance wording](tickets/E51-T02-plain-cues.md) | engineer | E51-T01 |
| [E51-T03 · Build the thin trial](tickets/E51-T03-trial-build.md) | engineer | E51-T01, E51-T02, E09-T99 accepted |
| [E51-T04 · Run the trial and measure return](tickets/E51-T04-trial-run.md) | engineer | E51-T03 |
| [E51-T05 · Decide a lighter process for code outside the trust core](tickets/E51-T05-process-tiers.md) | reviewer | none |
| [E51-T99 · Finalise and hand off](tickets/E51-T99-finalise.md) | reviewer | E51-T01, E51-T02, E51-T03, E51-T04, E51-T05 |

## Review

A trial build sends data off the machine, any participant's conversations reach the repository, or a process change lowers the checks on the evidence store, vault, rule engine, grades, verifier or scan. If demonstrated, assert `trial-breaks-custody`. Clear the finding only after a verified repair. Follow [initiation](../../INITIATION.md) for evidence and completion.

[Contract](epic-51.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-51-first-users-sooner.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
