# Epic 08 · Erasure, recovery and the anchor file

**Status** Done. Epic 08 closed on 2026-12-17 on CI run 49820988352 at `57715cf`, and `epic-08-closure-ready` derives in Hence. [E08-T01](tickets/E08-T01-key-file-rotation.md) (F5.1a) is done, on the epic-07 handoff that [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) records. [E08-T04](tickets/E08-T04-checkpoint-and-export.md) (F5.3) and [E08-T02](tickets/E08-T02-erasure-steps.md) (F5.1b) are done; [E08-T03](tickets/E08-T03-erasure-canary.md) (F5.2) and [E08-T06](tickets/E08-T06-recovery-key.md) (F5.5) are done; [E08-T05](tickets/E08-T05-erase-one-and-gate-b.md) (F5.4) is done, and gate B holds; [E08-T08](tickets/E08-T08-withdrawal.md), the person's withdrawal and restore of a record, is done; [E08-T07](tickets/E08-T07-erasure-survives-restore.md), an erasure re-applied after a restore, is done. The F5 milestone review is recorded in [finding 03](findings/03-milestone-review.md): no "must" finding, and five "should" findings, L01 to L05, which the owner decided on 2026-12-16 and which are fixed on the E08-T99 branch with five nit fixes. [E08-T99](tickets/E08-T99-finalise.md) is in review: CI on its fixes and the owner's Hence step are pending.

Build key-file rotation, erasure with its tombstone and matching copies, the erasure canary, checkpoints with the anchor file and offline export, and recovery. Record gate B before F6.

**Exit check** Erasure leaves only listed traces, exports verify offline, a restore works from the recovery secret alone, and gate B is recorded in docs/decisions.md.

**Entry** Accept [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) and assert `epic-07-handoff-accepted` in this plan. E08-T01 (F5.1a) and E08-T04 (F5.3) are the root tasks inside it.

**Handoff** Provide key-file rotation, erasure with its tombstone and matching copies, the erasure canary, checkpoints, the anchor file and offline export, and recovery with `restore` in `pneuma-vault`; the `erase-one` scenario; the vault crate contract and its vectors; gate B's record and the `docs/decisions.md` entries for questions 4, 7, 20 and 26; and the ticket Results at the checked revision to Epics 09, 16, 17 and 22. Continue with [Epic 09](../epic-09-scale-and-gate-c/README.md), [Epic 16](../epic-16-idle-pass-and-verifier/README.md), [Epic 17](../epic-17-freeze-and-hardening/README.md) and [Epic 22](../epic-22-security-and-platform/README.md) after review.

## Demo

Run erase-one: the canary text is gone from every file, the chain verifies and the export checks offline.

1. The `erase-one` scenario, `crates/pneuma-synth/scenarios/erase-one.json`, erases a cited record that has a paste copy.
2. Every file under the vault and the test's temporary folder is searched. The canary text, salt, data key and wrapped key have no hit, and every hit of the record id, content hash or blob id lies in a class the tombstone lists.
3. The erasure result names the paste copy, and recall of the erased record's words finds the paste, never the erased record. The old key-file generation no longer opens, and `verify_store` passes.
4. The verifier lists the record as erased, not missing, and replay from logged check facts gives the written grades (gate B).
5. The export verifies in a fresh process, and the anchor file is checked after growth and at equal size.
6. After two erasures and rotations, `restore` from the recovery secret alone opens every surviving blob and neither erased one (F5.5).

## Reuse from earlier work

| Earlier work | What Epic 08 reuses |
|---|---|
| [E07-T01](../epic-07-vault-and-spine/tickets/E07-T01-vault-core.md) | The blob and key-file formats, the recovery public key in the key file, the `KeyStore` and `Entropy` seams, and custody of at most two generations. |
| [E07-T02](../epic-07-vault-and-spine/tickets/E07-T02-vault-writes.md) and [E07-T03](../epic-07-vault-and-spine/tickets/E07-T03-vault-reads.md) | The `FaultPoint` seam, `sync_durable`, the idempotency map with each live record's keyed witness hash, `BlobState` and `export`. |
| [E07-T07](../epic-07-vault-and-spine/tickets/E07-T07-thin-verify.md) and [E07-T08](../epic-07-vault-and-spine/tickets/E07-T08-three-turns-spine.md) | The thin verifier, the export checker, the scenario format and the runner on both log kinds. |
| [E06-T02](../epic-06-decide-and-state/tickets/E06-T02-state-reference-fold.md) | Question 4's fold part, taken at F3.5a: items counted while a record verified stay counted, up to the erasure's seq. |
| CER at the pinned commit `015d60cd31265d56bf155ece4e653e0afcad8ed5` | `checkpoint` with a `Signer`, `SeedSigner`, the consistency proof, `SqliteLog::open`, `export` and `verify_store`, used unchanged. |

## Planning artifacts

- [Contract](epic-08.contract.yaml)
- [Hence SPL plan](epic-08-erasure-and-recovery.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E08-T01 · F5.1a Key-file rotation](tickets/E08-T01-key-file-rotation.md) | engineer | [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) | Done |
| [E08-T02 · F5.1b Erasure steps and matching copies](tickets/E08-T02-erasure-steps.md) | engineer | [E08-T01](tickets/E08-T01-key-file-rotation.md) | Done |
| [E08-T03 · F5.2 Erasure canary, remains check and matching copies](tickets/E08-T03-erasure-canary.md) | engineer | [E08-T02](tickets/E08-T02-erasure-steps.md) | Done |
| [E08-T04 · F5.3 Checkpoint, anchor file and offline export](tickets/E08-T04-checkpoint-and-export.md) | engineer | [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) | Done |
| [E08-T05 · F5.4 erase-one scenario, seeded erasures and gate B](tickets/E08-T05-erase-one-and-gate-b.md) | engineer | [E08-T03](tickets/E08-T03-erasure-canary.md) and [E08-T04](tickets/E08-T04-checkpoint-and-export.md) | Done |
| [E08-T06 · F5.5 Recovery key format and restore](tickets/E08-T06-recovery-key.md) | engineer | [E08-T02](tickets/E08-T02-erasure-steps.md) | Done |
| [E08-T07 · Erasure survives a restore](tickets/E08-T07-erasure-survives-restore.md) | engineer | [E08-T05](tickets/E08-T05-erase-one-and-gate-b.md) and [E08-T06](tickets/E08-T06-recovery-key.md) | Done |
| [E08-T08 · Withdraw and restore a record](tickets/E08-T08-withdrawal.md) | engineer | [E08-T02](tickets/E08-T02-erasure-steps.md) | Done |
| [E08-T99 · Finalise and hand off](tickets/E08-T99-finalise.md) | reviewer | [E08-T05](tickets/E08-T05-erase-one-and-gate-b.md), [E08-T06](tickets/E08-T06-recovery-key.md), [E08-T07](tickets/E08-T07-erasure-survives-restore.md) and [E08-T08](tickets/E08-T08-withdrawal.md) | Done |

Handoffs are whole-epic. F5.3 needs only F4.2b ([E07-T03](../epic-07-vault-and-spine/tickets/E07-T03-vault-reads.md)), but the plan waits for E07-T99.
