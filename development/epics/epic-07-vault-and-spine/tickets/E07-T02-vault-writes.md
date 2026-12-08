# E07-T02 · F4.2a pneuma-vault writes: init, rule-set records, batches and durable commits

## Summary

**Role** engineer. **Target** `pneuma-vault`'s init and open, rule-set records, `write_capture`, `append_events`, `sync_durable` on the log and the `FaultPoint` seam. **Depends on** [E07-T01](E07-T01-vault-core.md) and [E06-T99](../../epic-06-decide-and-state/tickets/E06-T99-finalise.md).

## Tasks

1. Build `init` and open over CER. `store/` holds CER files only, and `init` needs it empty.
2. Write each shipped rule set as a rule-set record at `init`, and again at the next open only when its hash changes.
3. Write a capture as one `commit`, and events with `append_if_heads`, where a duplicate of a deterministic event is success.
4. Call `sync_durable` on `store/log.db-wal`, opened read-only, after each `commit` and before any receipt.
5. Add the `FaultPoint` seam, the orphan sweep at start-up and identical-bytes retries.
6. Record question 25's default in `docs/decisions.md`.
7. Open each write batch at a `received_at` past the last batch's, waiting for the clock or refusing to write ([state crate contract](../../../../docs/contracts/state.md), reading 1; [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner), question 28, whose default the plan takes). The question's alternative, a batch marker in the profile fixed at gate D, would remove this task and its criterion; the owner may still choose it before the profile freezes.

## Acceptance criteria

- [ ] RULE-07-03. Batch, duplicate, stale-heads, rule-set-record and fault-point tests pass on MemLog and SqliteLog.
- [ ] RULE-07-03. The counting seam shows sync_durable before every receipt.
- [ ] RULE-07-03. Retries succeed only on identical bytes.
- [ ] RULE-07-09. Under a clock that repeats, steps back or moves less than a millisecond, no two batches share a `received_at`.
- [ ] RULE-07-01. Zero unexplained mutants, CI is green, and question 25's default is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-vault
cargo run --locked -p pneuma-scan -- deletes
cargo mutants -p pneuma-vault
```

The `macos` job runs the vault tests on Apple's path, where `sync_durable` is expected to issue `F_FULLFSYNC`. Its cost per batch is measured on a Mac in [E20-T01](../../epic-20-mac-timings-and-idle/tickets/E20-T01-flush-cost.md).

## Notes

Step F4.2a in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3](../../../../docs/foundation.md#pneuma-vault-f4-erasure-f5), "Init and open", "One batch per capture" and "Durable on macOS", and [5.8](../../../../docs/foundation.md#58-pneuma-vault), "Batches", "Rule-set records", "Durability seam" and "Fault points".

F4.2a needs F4.1 and F3.4 ([E06-T01](../../epic-06-decide-and-state/tickets/E06-T01-decide-crate.md)), not all of Epic 06. Handoffs are whole-epic, so the plan waits for E06-T99.

Question 25 is in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner). Its alternative needs a CER change and a new pin, so only the owner can choose it ([finding 02](../findings/02-open-questions.md)).

The orphan sweep removes files. `pneuma-scan deletes` allows that only there, in the erasure module and in tests ([scan.md](../../../../docs/contracts/scan.md#12-the-delete-guard)).

## Result

Pending. Ticket verification not run.
