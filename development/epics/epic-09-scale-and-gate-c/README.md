# Epic 09 · Scale and gate C

**Status** In progress. [E09-T01](tickets/E09-T01-similar-test-model.md) (F6.1), [E09-T02](tickets/E09-T02-record-generator.md) (F6.2) and [E09-T04](tickets/E09-T04-model-comparison-spike.md) (F6.4) are done. It took the epic-08 handoff on 2026-12-17. F6.3 now takes the verification, contention and snapshot follow-ups below. [E09-T03](tickets/E09-T03-timings-and-gate-c.md) is built and records that gate C does not hold. [E09-T05](tickets/E09-T05-batch-vault-syncs.md), the owner's choice after [E20-T01](../epic-20-mac-timings-and-idle/tickets/E20-T01-flush-cost.md) to batch the vault's syncs, is done: a capture batch with full flushes now takes 122 to 138 ms at p95 on the owner's Mac, closed on CI run 50061043531. The owner then decided on 2026-12-18 to make the fold layered, as gate C's amendment: [E09-T06](tickets/E09-T06-layered-fold.md) is done: each item's fold work no longer grows with the log, and a recount of the 8,000-record vault fell from 440 s to 3.4 s on the owner's Mac, closed on CI run 50232176271. E09-T03 closes on the scale run measured again at 50,000 records.

Build pneuma-similar with the integer test model, the 50,000-record generator and the timing binaries, record gate C, and run the model comparison spike. F6.1 can start beside F5.

**Exit check** Every foundation 5.11 measure except the quote check is within its limit on the Linux runner, or gate C's amendment is recorded, and the model comparison spike is recorded.

**Entry** Accept [E04-T99](../epic-04-place-and-match/tickets/E04-T99-finalise.md) for F6.1 and F6.4, [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) for F6.2 and [E08-T99](../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md) for F6.3, and assert each handoff in this plan as it is accepted. Foundation 7.1 lets F6.1 run beside F5. E09-T03 also waits for [Epic 48](../epic-48-compact-index/README.md)'s compact index, so the rerun is measured against the 300 MB limit.

**Handoff** Provide `pneuma-similar` with the integer test model, the similar crate contract and its vectors, the 50,000-record generator, the timing binaries and the `scale` job, gate C's record, the model comparison spike note, the `docs/decisions.md` entries for questions 11 and 23 and the ticket Results at the checked revision to Epics 13, 15, 17, 20 and 21. Continue with [Epic 13](../epic-13-quotes/README.md), [Epic 15](../epic-15-recall-in-full/README.md), [Epic 17](../epic-17-freeze-and-hardening/README.md), [Epic 20](../epic-20-mac-timings-and-idle/README.md) and [Epic 21](../epic-21-model-and-quote-limits/README.md) after review.

## Demo

Run the scale job and compare timings.json with foundation 5.11's limits.

1. `cargo test --locked -p pneuma-similar` checks the test model against the Python vectors: ties by id, an empty list and a notice when the model fails, and a rebuild beside the old index while queries are served.
2. `cargo run --locked -p pneuma-scan -- deps` finds no path from a crate that decides, counts or places to `pneuma-similar`.
3. The `rust` job builds the 2,000-record vault in two processes and compares their outputs byte for byte.
4. The `scale` job builds the 50,000-record vault from seed 193 through the real write path, then runs the timing binaries.
5. `timings.json` gives the median and p95 of each measure. Each is read against its limit in foundation 5.11; the quote check waits for F7.1.

## Reuse from earlier work

| Earlier work | What Epic 09 reuses |
|---|---|
| [E04-T03](../epic-04-place-and-match/tickets/E04-T03-match-part-one.md) | `pneuma-match` part 1, the one step F6.1 depends on (F3.2). |
| [E07-T08](../epic-07-vault-and-spine/tickets/E07-T08-three-turns-spine.md) | The scenario format, the seeded pseudo-word generator and the runner, which the generator drives through the real write path. |
| [E07-T02](../epic-07-vault-and-spine/tickets/E07-T02-vault-writes.md) to [E07-T06](../epic-07-vault-and-spine/tickets/E07-T06-thin-recall.md) | The vault, capture and thin recall that the timing binaries measure. Recall is timed first with the thin exact half. |
| [E08-T02](../epic-08-erasure-and-recovery/tickets/E08-T02-erasure-steps.md) and [E08-T04](../epic-08-erasure-and-recovery/tickets/E08-T04-checkpoint-and-export.md) | Erasure and checkpoints, timed as erase one and the end-of-run checkpoint. |
| [E06-T03](../epic-06-decide-and-state/tickets/E06-T03-state-fold.md) | The `pneuma-state` fold, timed from scratch as the full recount until the idle pass exists. |
| [Gate A](../../../docs/decisions.md#gate-a) in `docs/decisions.md` | Reading 54's case, which the third recheck left to F6.3's scale job: the fate step's comparisons grow with the square of the heads under one key. |
| CER at the pinned commit `015d60cd31265d56bf155ece4e653e0afcad8ed5` | CER's own times on Linux, which foundation 5.11 quotes: 10.24 s for the writes at batch 5, 0.0317 s for a checkpoint and 2.62 s for `verify_store`. |

## Planning artifacts

- [Contract](epic-09.contract.yaml)
- [Hence SPL plan](epic-09-scale-and-gate-c.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E09-T01 · F6.1 pneuma-similar with the integer test model](tickets/E09-T01-similar-test-model.md) | engineer | [E04-T99](../epic-04-place-and-match/tickets/E04-T99-finalise.md) | Done |
| [E09-T02 · F6.2 50,000-record generator with the stated shape and per-push determinism](tickets/E09-T02-record-generator.md) | engineer | [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) and [E09-T01](tickets/E09-T01-similar-test-model.md) | Done |
| [E09-T03 · F6.3 Timing binaries, scale job and gate C](tickets/E09-T03-timings-and-gate-c.md) | engineer | [E09-T02](tickets/E09-T02-record-generator.md), [E08-T99](../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md), [E09-T06](tickets/E09-T06-layered-fold.md), [E09-T07](tickets/E09-T07-indexed-verification.md), [E09-T08](tickets/E09-T08-capture-contention.md) and [E09-T09](tickets/E09-T09-snapshot-load.md) | [plan](epic-09-scale-and-gate-c.spl) |
| [E09-T04 · F6.4 Similarity model comparison spike](tickets/E09-T04-model-comparison-spike.md) | engineer | [E09-T01](tickets/E09-T01-similar-test-model.md) | Done |
| [E09-T05 · Batch the vault's syncs](tickets/E09-T05-batch-vault-syncs.md) | engineer | [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) and [E08-T99](../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md); from [E20-T01](../epic-20-mac-timings-and-idle/tickets/E20-T01-flush-cost.md) | Done |
| [E09-T06 · The layered fold](tickets/E09-T06-layered-fold.md) | engineer | [E09-T02](tickets/E09-T02-record-generator.md) and [E08-T99](../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md); from the owner's decision of 2026-12-18 on gate C's amendment | Done |
| [E09-T07 · Verify the complete log with bounded lookups](tickets/E09-T07-indexed-verification.md) | engineer | E09-T06 | [record](tickets/E09-T07-indexed-verification.md) |
| [E09-T08 · Explain and bound the wait behind idle writes](tickets/E09-T08-capture-contention.md) | engineer | E09-T05, E09-T06 | [record](tickets/E09-T08-capture-contention.md) |
| [E09-T09 · Load the thin exact index from its sealed snapshot](tickets/E09-T09-snapshot-load.md) | engineer | E07 and E08 handoffs, E09-T02 | [record](tickets/E09-T09-snapshot-load.md) |
| [E09-T99 · Finalise and hand off](tickets/E09-T99-finalise.md) | reviewer | [E09-T03](tickets/E09-T03-timings-and-gate-c.md), [E09-T04](tickets/E09-T04-model-comparison-spike.md), [E09-T05](tickets/E09-T05-batch-vault-syncs.md), [E09-T06](tickets/E09-T06-layered-fold.md), [E09-T07](tickets/E09-T07-indexed-verification.md), [E09-T08](tickets/E09-T08-capture-contention.md) and [E09-T09](tickets/E09-T09-snapshot-load.md) | [plan](epic-09-scale-and-gate-c.spl) |

Handoffs are whole-epic. F6.1 needs only F3.2 ([E04-T03](../epic-04-place-and-match/tickets/E04-T03-match-part-one.md)) and can run beside F5. F6.2 needs F4.7 and F6.1, and F6.3 needs F6.2 and F5.4. E09-T05 is a root task that needs only the vault of Epics 07 and 08; the owner chose it on 2026-12-17 after E20-T01 measured the full flush on the Mac. E09-T06 makes the fold layered, as the owner decided on 2026-12-18 after gate C failed. E09-T03 closes on the scale rerun after verification, contention and the thin snapshot path are checked. The plan waits for E04-T99, E07-T99 and E08-T99 ([finding 02](findings/02-early-start.md)).
