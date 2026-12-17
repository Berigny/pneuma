# Epic 20 · Mac timings and idle-pass settings

**Status** In progress. [E20-T01](tickets/E20-T01-flush-cost.md) is done: a capture batch with full flushes takes about 300 ms at p95 on the owner's Mac, closed on CI run 49994969191. The owner chose to batch the vault's syncs (question 25). Each other ticket waits for its foundation epic.

Time the full flushes, gate C's measures and the idle pass on the owner's Mac, then propose the idle-pass settings for the owner's decision.

**Exit check** The full-flush cost, gate C's measures and the idle pass are timed on a Mac, and the idle-pass settings are the owner's recorded decision.

**Entry** Accept [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and assert `epic-18-handoff-accepted` in this plan. E20-T01 also needs [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md), E20-T02 needs [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md) and E20-T03 needs [E16-T99](../epic-16-idle-pass-and-verifier/tickets/E16-T99-finalise.md), each asserted as its handoff. E20-T01 to E20-T03 are root tasks inside it.

**Handoff** Provide the full-flush cost per batch on a Mac, gate C's measures timed on a Mac beside the Linux runner's, the idle-pass measures on a synthetic 50,000-record vault, the owner's idle-pass settings in `docs/decisions.md` and the ticket Results at the checked revision to Epic 23. Continue with [Epic 23](../epic-23-app-and-ingester/README.md) after review.

## Demo

Run the timing binaries on the Mac beside the Linux runner's `timings.json`.

1. A release build of the timing binaries runs on the Mac against the 50,000-record synthetic vault.
2. Each measure's median and p95 sit beside the Linux runner's, each limit marked met or not.
3. The flush cost per batch is shown with `sync_durable` counted and with it stubbed out.
4. The day's run with a capture every second shows the capture wait at p95 and whether the idle pass finished.

## Reuse from earlier work

| Earlier work | What Epic 20 reuses |
|---|---|
| [E07-T02](../epic-07-vault-and-spine/tickets/E07-T02-vault-writes.md) | `sync_durable` on `store/log.db-wal` after each `commit`, behind a counting seam, and question 25's default. |
| [E09-T02](../epic-09-scale-and-gate-c/tickets/E09-T02-record-generator.md) and [E09-T03](../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md) | The 50,000-record generator, the timing binaries, the `scale` job's `timings.json` and gate C's record. |
| [E13-T01](../epic-13-quotes/tickets/E13-T01-quote-check.md) | The quote-check timing, added to the `scale` job at F7.1. |
| [E16-T01](../epic-16-idle-pass-and-verifier/tickets/E16-T01-idle-pass.md) | `pneuma-idle` with resume, budgets as settings and one checkpoint per finished run. |

## Planning artifacts

- [Contract](epic-20.contract.yaml)
- [Hence SPL plan](epic-20-mac-timings-and-idle.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E20-T01 · Measure the full-flush cost on a Mac](tickets/E20-T01-flush-cost.md) | engineer | [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) | Done |
| [E20-T02 · Run the timing binaries on a Mac](tickets/E20-T02-mac-timings.md) | engineer | [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md) | Planned |
| [E20-T03 · Measure the idle pass on a Mac](tickets/E20-T03-idle-pass-spike.md) | engineer | [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and [E16-T99](../epic-16-idle-pass-and-verifier/tickets/E16-T99-finalise.md) | Planned |
| [E20-T04 · Propose the idle-pass settings](tickets/E20-T04-idle-settings.md) | engineer | [E20-T01](tickets/E20-T01-flush-cost.md), [E20-T02](tickets/E20-T02-mac-timings.md) and [E20-T03](tickets/E20-T03-idle-pass-spike.md) | Planned |
| [E20-T99 · Finalise and hand off](tickets/E20-T99-finalise.md) | reviewer | [E20-T04](tickets/E20-T04-idle-settings.md) | Planned |

Handoffs are whole-epic. E20-T01 to E20-T03 can start as soon as their own foundation epic is accepted. E20-T04 needs all three.
