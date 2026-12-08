# Finding 03 · CER's SqliteLog is one writer under a lease

- **Kind** Fact from the plan's risk register and the vault's design.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E07-T02, E07-T03, RULE-07-03, RULE-07-04 and CLAIM-07-02.

## What was checked

- Risk 4 in [foundation 7.3](../../../../docs/foundation.md#73-risk-register).
- [Foundation 3.3, `pneuma-vault`](../../../../docs/foundation.md#pneuma-vault-f4-erasure-f5): "Idempotency", "One batch per capture" and "Durable on macOS".
- [Foundation 5.8](../../../../docs/foundation.md#58-pneuma-vault): "Batches", "Idempotency", "Durability seam" and "Fault points".

## What was found

| Source of the risk | What F4 builds against it |
|---|---|
| One writer under CER's lease (CER `crates/evidence-store/src/sqlite/mod.rs:174`, `sqlite/lease.rs:1-43`) | One ingester holds the lease. Events in a lane use `append_if_heads`, so a race gives `S_STALE_HEADS`, never a fork (F4.2a). |
| Captures carry a random salt, so CER cannot see a second delivery as a duplicate | The idempotency map, looked up inside the lease before a blob is sealed. A hit returns the original receipts and writes nothing (F4.2b). |
| On macOS a committed batch may sit in the drive's cache | `sync_durable` on `store/log.db-wal` after each `commit` and before any receipt, behind a counting seam (F4.2a, question 25). |
| A crash between the blob's sync and `commit`, or after `commit` with the map's file lost | An orphan blob swept at start-up, and the map rebuilt from the keys inside each live record's blob (F4.2b). |
| A checkpoint re-hashes every entry | Timed at gate C (F6.3), not here. |

## Consequence

CLAIM-07-02 rests on E07-T02's fault-point and counting-seam tests and on E07-T03's two crash cases, all on both log kinds. Risk 4 is also retired at F5.1a and at F6.3, where the capture wait is timed; this epic shows only that nothing is lost or written twice.
