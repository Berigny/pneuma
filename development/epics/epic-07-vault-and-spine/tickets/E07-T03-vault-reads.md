# E07-T03 · F4.2b pneuma-vault reads: idempotency map, fact log, blob state, hit verification and export

## Summary

**Role** engineer. **Target** `pneuma-vault`'s idempotency map, `Written`, `facts()`, `open_blob` with `BlobState`, `verify_hit` and `export`. **Depends on** [E07-T02](E07-T02-vault-writes.md).

## Tasks

1. Build the idempotency map. It is looked up inside the lease before a blob is sealed, and a hit returns the original receipts read back from the log and writes nothing. Keep it in memory, sealed beside the index snapshot, and rebuild it past its header's seq from the keys inside each live record's blob.
2. Return `Written::New` or `Written::Already`, and keep each live record's keyed witness hash in the map.
3. Expose `facts()` as a `FactLog`, and `open_blob` with `BlobState`.
4. Build `verify_hit`: one `prove::inclusion` at open against the newest checkpoint (CER `prove.rs:157`), with leaf hashes kept in memory; then, per hit, the object re-hashed and the blob checked. Entries after the checkpoint are checked along the chain.
5. Export through CER's `export`, plus codes and rule sets.

## Acceptance criteria

- [ ] RULE-07-04. A second delivery of a turn, and of its prompt, returns the original receipts, creates no blob file and leaves the log head unchanged. Two stops with different bytes give two records.
- [ ] RULE-07-04. Both crash cases pass: a crash between the blob's sync and `commit`, and one after `commit` with the map's file lost.
- [ ] RULE-07-06. An edited object row in a copy of `log.db` fails only its own hit, and an edited entry fails the open-time check.
- [ ] RULE-07-04 and RULE-07-06. Every test passes on MemLog and SqliteLog.
- [ ] RULE-07-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-vault
cargo mutants -p pneuma-vault
```

## Notes

Step F4.2b in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3](../../../../docs/foundation.md#pneuma-vault-f4-erasure-f5), "Idempotency", "Reads", "Hit verification" and "Export", and [5.8](../../../../docs/foundation.md#58-pneuma-vault), "Idempotency" and "Hit verification".

CLAIM-07-02 rests on this ticket and on [E07-T02](E07-T02-vault-writes.md) ([finding 03](../findings/03-single-writer.md)).

A re-delivery after erasure (question 26) is F5.1b's, in [E08-T02](../../epic-08-erasure-and-recovery/tickets/E08-T02-erasure-steps.md).

## Result

Pending. Ticket verification not run.
