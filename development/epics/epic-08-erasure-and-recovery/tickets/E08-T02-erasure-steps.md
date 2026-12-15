# E08-T02 · F5.1b Erasure steps and matching copies

## Summary

**Role** engineer. **Target** the erasure module of `pneuma-vault`, which owns every delete, and the `Erasure` result. **Depends on** [E08-T01](E08-T01-key-file-rotation.md).

## Tasks

1. Build erasure steps 1 to 7 of foundation 3.3: delete the data key; rotate; remove the blob, index rows, idempotency rows and similarity entries through the `Derived` trait; reseal both indexes and the map; drop and reopen CER's writer with readers closed; append the tombstone `pneuma/erasure@1` with its remains and removed lists.
2. Keep a key built from a client event id as an erased row (question 26).
3. List matching copies (siblings, witnesses and same-hash copies by keyed witness hash) in `Erasure`, and name each that stays in the tombstone.
4. Add `ErasureStep::ALL`, a `FaultPoint` at each step, and a hand mutant that drops a step in `tools/hand_mutants.toml`.
5. Record the defaults of questions 20 and 26.

## Acceptance criteria

- [ ] RULE-08-02 and RULE-08-04. A crash at every step leaves a vault that verifies, and the result lists matching copies.
- [ ] RULE-08-02. Removing any `ErasureStep` fails a test, and the hand mutant that drops a step fails.
- [ ] RULE-08-04. A re-delivery after erasure behaves as question 26's default says.
- [ ] RULE-08-01. Zero unexplained mutants, CI is green, and the defaults of questions 20 and 26 are recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-vault
python3 -B tools/hand_mutants.py
cargo run --locked -p pneuma-scan -- deletes
cargo mutants -p pneuma-vault
```

## Notes

Step F5.1b in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-vault`](../../../../docs/foundation.md#pneuma-vault-f4-erasure-f5), "Erasure" and "Matching copies", and design 6, ["Writing"](../../../../docs/design.md#writing).

The erasure module owns every delete. `pneuma-scan deletes` allows removals there, in the orphan sweep and in tests ([scan.md](../../../../docs/contracts/scan.md#12-the-delete-guard)).

Questions 20 and 26 are in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner). Question 20 keeps CER unchanged: the writer is dropped and reopened through CER's own `SqliteLog::open` ([finding 02](../findings/02-open-questions.md)).

Handoffs are whole-epic, so the plan waits for E07-T99, which closed on 2026-12-14 ([its Result](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md#result)). Built on E08-T01's rotation and E08-T04's changes to `pneuma-vault`.

## Result

In progress, on 2026-12-15.

Built the erasure of one blob record in the new `crates/pneuma-vault/src/erasure.rs`, which with the start-up sweep is the only module that removes a file. `Vault::erase` takes the vault and gives it back in `Erased`, since step 6 drops the log's writer, and runs foundation 3.3's seven steps, each followed by `FaultPoint::erasure(step)` and listed in `ErasureStep::ALL`: the record's data key dropped and the key file written again; a change of generation through E08-T01's `rotate`, split as steps 2 and 3 at the change's recovery copy; the blob folder, the record's idempotency rows but the kept key, its witness row and its entries in each `Derived` store removed; the map and each derived store's snapshot sealed under the new snapshot key; the writer dropped and opened again through `Ledger::reopen` (`SqliteLog::open` on disk, question 20); and the tombstone `pneuma/erasure@1` appended with its `remains`, `removed`, `copies` and `kept`. Before step 1 it lists the matching copies (siblings, fold versions, witness-joined records and same keyed witness hash from the map), which the tombstone names, and refuses with `unknown-record`, `already-erased`, `bad-role`, `wrong-key` or `record`, the three new codes after `no-checkpoint`. Question 26's default: the caller names the key built from the client's event id, the map keeps it as an erased row, a tombstone read at start-up keeps it through a rebuild, and a re-delivery keyed by it is the new `Written::Erased` with the original receipts, writing nothing; a witness-hash key is dropped. `Vault::erase_without` leaves one step out for the removal test. The tombstone's Python reference is `tools/ref/vault.py`'s `tombstone`, with vectors T1-T7 in `spikes/vectors/vault/tombstone.json`, which `tests/vectors.rs` reproduces byte for byte. `tests/erasure.rs` runs the erasure, a crash at each step, each step left out, the re-delivery and the refusals on `MemLog` and `SqliteLog`. The hand list adds three mutants: step 1 dropped, step 6 dropped, and the kept key lost on a rebuild. The readings are the vault contract's section 15 and readings 46 to 57, and `docs/decisions.md` (2026-12-15, "Readings of the erasure steps") records the defaults of questions 20 and 26. The capturer marks a held batch erased in the same way when the record its key names is erased (capture contract, reading 43), so a re-delivery through capture is `Written::Erased` too (`capture::an_erased_reply_delivered_again_is_marked_erased_in_memory` and `_on_disk`); the exact and similarity indexes implement `Derived` when each gets a snapshot file.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:erasure-steps"
context = "epic-08"
goal = "Erase a record's content in seven steps, each with its fault point, list its matching copies in the result and the tombstone, and keep a client event id's key as an erased row."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-08-02-04-crash"
says = "A crash at every erasure step leaves a vault that verifies, and the result lists matching copies."
artifacts = [{ path = "docs/contracts/vault.md", section = "15.6 A crash, and retries" }, { path = "crates/pneuma-vault/src/erasure.rs" }, { path = "crates/pneuma-vault/tests/erasure.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test erasure", by = "local" }]
captured = []

[[claim]]
id = "rule-08-02-removal"
says = "Removing any ErasureStep fails a test, and the hand mutant that drops a step fails."
artifacts = [{ path = "docs/contracts/vault.md", section = "Ablation" }, { path = "tools/hand_mutants.toml" }, { path = "crates/pneuma-vault/tests/erasure.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test erasure leaving_out", by = "local" }, { command = "python3 -B tools/hand_mutants.py --check", by = "local" }]
captured = []

[[claim]]
id = "rule-08-04-redelivery"
says = "A re-delivery after erasure behaves as question 26's default says."
artifacts = [{ path = "docs/contracts/vault.md", section = "15.5 Question 26: the kept key and a re-delivery" }, { path = "crates/pneuma-vault/src/idem.rs" }, { path = "crates/pneuma-vault/src/vault.rs" }, { path = "crates/pneuma-capture/src/capturer/adapt.rs" }, { path = "crates/pneuma-capture/tests/capture.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test erasure redelivery", by = "local" }, { command = "cargo test --locked -p pneuma-capture --test capture an_erased_reply", by = "local" }]
captured = []

[[claim]]
id = "rule-08-01"
says = "Zero unexplained mutants, CI is green, and the defaults of questions 20 and 26 are recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Readings of the erasure steps" }, { path = "docs/contracts/vault.md", section = "cargo-mutants" }]
checks = [{ command = "cargo mutants --in-diff", by = "local" }, { command = "python3 -B tools/make_vault_vectors.py --check", by = "local" }]
captured = []
```
