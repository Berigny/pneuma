# Finding 02 · Questions 4, 7, 20 and 26 are due in F5

- **Kind** Fact from the plan's open questions and the decision record.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E08-T02, E08-T05, E08-T06, RULE-08-01, CLAIM-08-01 and CLAIM-08-03.

## What was checked

- Questions 4, 7, 20 and 26 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner).
- [docs/decisions.md](../../../../docs/decisions.md#defaults-taken), 2026-12-07, "Defaults taken".

## What was found

| Question | Default, and where it is taken |
|---|---|
| 20, rebuilding the write-ahead log | With readers closed, drop and reopen CER's writer through `SqliteLog::open`, so SQLite folds `log.db-wal` into `log.db`. CER is unchanged, and the canary proves no stale page survives. Taken at F5.1b ([E08-T02](../tickets/E08-T02-erasure-steps.md)). |
| 26, a re-delivery after erasure | A key built from the client's own event id stays as an erased row, and a re-delivery returns the original receipt marked erased and writes nothing. A key built from the witness hash is dropped, so such a re-delivery writes a new record. Taken at F5.1b ([E08-T02](../tickets/E08-T02-erasure-steps.md)). |
| 4, a cited record later erased | The fold part was taken at F3.5a on 2026-12-07. The verifier's part, listing the record as erased and the tombstone's events with ids only, is taken at F5.4 ([E08-T05](../tickets/E08-T05-erase-one-and-gate-b.md)). |
| 7, recovery with a changing key-encryption key | Seal each new key-file key to a recovery public key (X25519 key agreement, then XChaCha20-Poly1305), adding `x25519-dalek` 3.0.0 (BSD-3-Clause). Taken at F5.5 ([E08-T06](../tickets/E08-T06-recovery-key.md)). The keychain and the show-once screen wait for the app. |

## Consequence

Questions 7, 20 and 26 are not in `docs/decisions.md` yet, and question 4 is there in part. Each ticket records its default, or the owner's other choice (RULE-08-01). Question 7's alternative, a stable vault key that the recovery key wraps, opens older key-file copies; choosing it would change F5.5's tests.
