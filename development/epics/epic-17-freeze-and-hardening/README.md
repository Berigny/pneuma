# Epic 17 · Freeze and hardening

**Status** Planned. Starts after acceptance of [E16-T99](../epic-16-idle-pass-and-verifier/tickets/E16-T99-finalise.md); F11.1 also needs [E15-T99](../epic-15-recall-in-full/tickets/E15-T99-finalise.md), [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md) and [E08-T99](../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md). Milestone F11 has not started.

Freeze the profile at gate D as a checklist CI runs, then run the content canary, workspace mutants and the MVP suite. This ends the foundation.

**Exit check** Gate D holds as a checklist CI runs, the content canary finds nothing, no mutant is unexplained, and every CI-runnable MVP check passes on both log kinds.

**Entry** Accept [E08-T99](../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md), [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md), [E15-T99](../epic-15-recall-in-full/tickets/E15-T99-finalise.md) and [E16-T99](../epic-16-idle-pass-and-verifier/tickets/E16-T99-finalise.md), and assert each handoff in this plan. E17-T01 (F11.1) is the root task inside it.

**Handoff** Provide the frozen profile and gate D's record, the checklist job in CI, the content canary, the workspace mutants run, the MVP suite on both log kinds, the owner's review of questions 2 and 5 in `docs/decisions.md` and the ticket Results at the checked revision to Epic 23. This ends the foundation. Continue with [Epic 23](../epic-23-app-and-ingester/README.md) after review.

## Demo

Run the MVP suite on MemLog and SqliteLog, and the freeze checklist in CI.

1. The checklist job checks every crate contract's sections and readings, case-id coverage, the leak scan, a link check over `docs/`, the schema hashes and every vector in Rust, Python and Node.
2. The content canary finds no canary text in the log, events, reasons, run reports, errors or exports of any scenario.
3. `cargo mutants` over the workspace leaves no unexplained survivor, and every hand mutant fails its case.
4. The MVP suite runs every CI-runnable check on MemLog and SqliteLog, and the nightly 50,000-record run stays within gate C's limits.
5. The four checks that need the real app are listed with the first-slice tickets that run them.

## Reuse from earlier work

| Earlier work | What Epic 17 reuses |
|---|---|
| [E03-T02](../epic-03-profile-and-grades/tickets/E03-T02-profile-crate.md) and [E03-T03](../epic-03-profile-and-grades/tickets/E03-T03-node-cross-check.md) | The profile crate, the schema files under `schemas/pneuma/` and the Node cross-check of every profile vector. |
| [E01-T02](../epic-01-guards-and-plumbing/tickets/E01-T02-vector-layout.md) and [E01-T03](../epic-01-guards-and-plumbing/tickets/E01-T03-leak-scan.md) | `tools/check_vectors.py`, which fails on a case id with no vector, and the leak scan. |
| [E01-T05](../epic-01-guards-and-plumbing/tickets/E01-T05-no-network-and-mutants.md) | The `no-network` job, the mutants workflow and the hand-mutant runner. |
| [E08-T03](../epic-08-erasure-and-recovery/tickets/E08-T03-erasure-canary.md) | The erasure canary, which the content canary widens to everything every scenario produces. |
| [E09-T02](../epic-09-scale-and-gate-c/tickets/E09-T02-record-generator.md) and [E09-T03](../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md) | The 50,000-record generator, the timing binaries and the `scale` job. |
| Epics [14](../epic-14-capture-and-verified-use/README.md), [15](../epic-15-recall-in-full/README.md) and [16](../epic-16-idle-pass-and-verifier/README.md) | The scenarios and the MVP checks each delivers, which the suite runs together. |

## Planning artifacts

- [Contract](epic-17.contract.yaml)
- [Hence SPL plan](epic-17-freeze-and-hardening.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E17-T01 · F11.1 Contract freeze (gate D) as a checklist CI runs](tickets/E17-T01-contract-freeze-gate-d.md) | engineer | [E16-T99](../epic-16-idle-pass-and-verifier/tickets/E16-T99-finalise.md), [E15-T99](../epic-15-recall-in-full/tickets/E15-T99-finalise.md), [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md) and [E08-T99](../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md) | Planned |
| [E17-T02 · F11.2a Content canary over everything the vault produces](tickets/E17-T02-content-canary.md) | engineer | [E17-T01](tickets/E17-T01-contract-freeze-gate-d.md) | Planned |
| [E17-T03 · F11.2b Mutants across the workspace](tickets/E17-T03-workspace-mutants.md) | engineer | [E17-T01](tickets/E17-T01-contract-freeze-gate-d.md) | Planned |
| [E17-T04 · F11.2c The MVP suite](tickets/E17-T04-mvp-suite.md) | engineer | [E17-T01](tickets/E17-T01-contract-freeze-gate-d.md) | Planned |
| [E17-T99 · Finalise and hand off](tickets/E17-T99-finalise.md) | reviewer | [E17-T02](tickets/E17-T02-content-canary.md), [E17-T03](tickets/E17-T03-workspace-mutants.md) and [E17-T04](tickets/E17-T04-mvp-suite.md) | Planned |

Handoffs are whole-epic. F11.1 needs F10.3 ([E16-T03](../epic-16-idle-pass-and-verifier/tickets/E16-T03-full-verifier.md)), F9.2 ([E15-T03](../epic-15-recall-in-full/tickets/E15-T03-get-brief-and-two-clients.md)), F9.3 ([E15-T04](../epic-15-recall-in-full/tickets/E15-T04-views.md)), F6.3 ([E09-T03](../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)) and F5.5 ([E08-T06](../epic-08-erasure-and-recovery/tickets/E08-T06-recovery-key.md)). The plan waits for E08-T99, E09-T99, E15-T99 and E16-T99.
