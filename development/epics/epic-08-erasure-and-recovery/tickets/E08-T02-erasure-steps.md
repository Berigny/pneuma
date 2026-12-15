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

- [x] RULE-08-02 and RULE-08-04. A crash at every step leaves a vault that verifies, and the result lists matching copies.
- [x] RULE-08-02. Removing any `ErasureStep` fails a test, and the hand mutant that drops a step fails.
- [x] RULE-08-04. A re-delivery after erasure behaves as question 26's default says.
- [x] RULE-08-01. Zero unexplained mutants, CI is green, and the defaults of questions 20 and 26 are recorded in `docs/decisions.md`.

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

Done on 2026-12-16.

Built the erasure of one blob record in the new `crates/pneuma-vault/src/erasure.rs`, which with the start-up sweep is the only module that removes a file. `Vault::erase` takes the vault and gives it back in `Erased`, since step 6 drops the log's writer, and runs foundation 3.3's seven steps, each followed by `FaultPoint::erasure(step)` and listed in `ErasureStep::ALL`: the record's data key dropped and the key file written again; a change of generation through E08-T01's `rotate`, split as steps 2 and 3 at the change's recovery copy; the blob folder, the record's idempotency rows but the kept key, its witness row and its entries in each `Derived` store removed; the map and each derived store's snapshot sealed under the new snapshot key; the writer dropped and opened again through `Ledger::reopen` (`SqliteLog::open` on disk, question 20); and the tombstone `pneuma/erasure@1` appended with its `remains`, `removed`, `copies` and `kept`. Before step 1 it lists the matching copies (siblings, fold versions, witness-joined records and same keyed witness hash from the map), which the tombstone names, and refuses with `unknown-record`, `already-erased`, `bad-role`, `wrong-key` or `record`, the three new codes after `no-checkpoint`. Question 26's default: the caller names the key built from the client's event id, the map keeps it as an erased row, a tombstone read at start-up keeps it through a rebuild, and a re-delivery keyed by it is the new `Written::Erased` with the original receipts, writing nothing; a witness-hash key is dropped. `Vault::erase_without` leaves one step out for the removal test. The tombstone's Python reference is `tools/ref/vault.py`'s `tombstone`, with vectors T1-T7 in `spikes/vectors/vault/tombstone.json`, which `tests/vectors.rs` reproduces byte for byte. `tests/erasure.rs` runs the erasure, a crash at each step, each step left out, the re-delivery and the refusals on `MemLog` and `SqliteLog`. The hand list adds three mutants: step 1 dropped, step 6 dropped, and the kept key lost on a rebuild. The readings are the vault contract's section 15 and readings 46 to 57, and `docs/decisions.md` (2026-12-15, "Readings of the erasure steps") records the defaults of questions 20 and 26. The capturer marks a held batch erased in the same way when the record its key names is erased (capture contract, reading 43), so a re-delivery through capture is `Written::Erased` too (`capture::an_erased_reply_delivered_again_is_marked_erased_in_memory` and `_on_disk`); the exact and similarity indexes implement `Derived` when each gets a snapshot file.

**Closed on 2026-12-16.** Before the merge, main was merged in twice, the second time after E14-T02, with both sides of `docs/decisions.md` kept. `Written` gained `Erased`, so the generated vault's runner from E09-T02 counts an erased delivery as nothing written. The capturer, which looks a delivery's keys up before the vault does, came back with `Already` for an erased row; its `already` now returns `Erased` when the record a held key names is erased (capture contract, reading 43), and `capture::an_erased_reply_delivered_again_is_marked_erased_in_memory` and `_on_disk`, which fail without the change, check it end to end. Pull request 23's mutants run 49593379956 passed with the hand list, and its push run 49593313996 passed 10 of 10 jobs. Merged to main as `13f6404`, whose CI run 49598875291 passed 10 of 10 jobs, its macOS job on a second attempt after the first found no runner; the record is pinned at that commit and cites the `rust` job's test report by name, and the `rust`, `vectors`, `scan` and `macos` jobs whole for CI staying green. The hand mutants of the removal claim run in the `mutants` workflow, which a record does not cite; they are named here.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:erasure-steps"
context = "epic-08"
goal = "Erase a record's content in seven steps, each with its fault point, list its matching copies in the result and the tombstone, and keep a client event id's key as an erased row."
commit = "13f64040807cf2ad7410ba86529734c70d1819c7"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-08-02-04-crash"
says = "A crash at every erasure step leaves a vault that verifies, and the result lists matching copies."
artifacts = [{ path = "docs/contracts/vault.md", section = "15.6 A crash, and retries", sha256 = "3b5ece17a9cda1be71bb42c9c5e5bf74abc756743062e4dc49ea2cf5c06e600c" }, { path = "crates/pneuma-vault/src/erasure.rs", sha256 = "4304e6987b6544c6288f83977253b4c2652d8ce5921f94952b208cd56c4e2021" }, { path = "crates/pneuma-vault/tests/erasure.rs", sha256 = "1b15e198d64cb29836c5866de61711df2e1765c143ad1a2d5c7c35e2a5667b29" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test erasure", by = "local" }]
captured = [
  { run = "49598875291", job = "rust", test = "pneuma-vault::erasure::a_crash_at_each_erasure_step_leaves_a_vault_that_verifies_in_memory", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-vault::erasure::a_crash_at_each_erasure_step_leaves_a_vault_that_verifies_on_disk", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-vault::erasure::an_erasure_removes_the_content_and_lists_the_copies_in_memory", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-vault::erasure::an_erasure_removes_the_content_and_lists_the_copies_on_disk", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-vault::erasure::each_tombstone_lists_what_names_its_record", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-vault::erasure::an_attestation_of_the_record_is_listed_as_remaining", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-vault::vectors::tombstones_seal_as_their_vectors_say", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
]

[[claim]]
id = "rule-08-02-removal"
says = "Removing any ErasureStep fails a test, and the hand mutant that drops a step fails."
artifacts = [{ path = "docs/contracts/vault.md", section = "Ablation", sha256 = "a2fed21c59edd5f20b1a0b6cd6cee3043374a12fdfe1947ccec5e17a233c5147" }, { path = "tools/hand_mutants.toml", sha256 = "0cb49d6cbe37e4559540af07b48a8ae80212899211fa1a75e349a4d18f8e93b1" }, { path = "crates/pneuma-vault/tests/erasure.rs", sha256 = "1b15e198d64cb29836c5866de61711df2e1765c143ad1a2d5c7c35e2a5667b29" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test erasure leaving_out", by = "local" }, { command = "python3 -B tools/hand_mutants.py --check", by = "local" }]
captured = [
  { run = "49598875291", job = "rust", test = "pneuma-vault::erasure::leaving_out_any_erasure_step_fails_in_memory", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-vault::erasure::leaving_out_any_erasure_step_fails_on_disk", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
]

[[claim]]
id = "rule-08-04-redelivery"
says = "A re-delivery after erasure behaves as question 26's default says."
artifacts = [{ path = "docs/contracts/vault.md", section = "15.5 Question 26: the kept key and a re-delivery", sha256 = "ae130ca469ad43e2133e49e0f5a81245fb2dbf83cba843cf2b3c1f6ec05be335" }, { path = "crates/pneuma-vault/src/idem.rs", sha256 = "f49115d545ff0fe1d7f085cbfd2f1e6c6de0b0ea061318f41cf265a697fc5dea" }, { path = "crates/pneuma-vault/src/vault.rs", sha256 = "9c265196f80f806f7b69b9ec72dc6938196547113bed533a7b9936508b9ccf7e" }, { path = "crates/pneuma-capture/src/capturer/adapt.rs", sha256 = "e723817d6a23922db541edfe7b052a6b3436672e0a4fb666960467ccbfb9c39c" }, { path = "crates/pneuma-capture/tests/capture.rs", sha256 = "0b652416a54e34a513606414dc2165e48032c43ed1ed65ed302ab406a9e3748e" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test erasure redelivery", by = "local" }, { command = "cargo test --locked -p pneuma-capture --test capture an_erased_reply", by = "local" }]
captured = [
  { run = "49598875291", job = "rust", test = "pneuma-vault::erasure::a_redelivery_after_erasure_keeps_question_26s_default_in_memory", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-vault::erasure::a_redelivery_after_erasure_keeps_question_26s_default_on_disk", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-vault::erasure::a_kept_key_is_checked_against_the_map_once_the_blob_is_gone", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-capture::capture::an_erased_reply_delivered_again_is_marked_erased_in_memory", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-capture::capture::an_erased_reply_delivered_again_is_marked_erased_on_disk", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
]

[[claim]]
id = "rule-08-01"
says = "Zero unexplained mutants, CI is green, and the defaults of questions 20 and 26 are recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Readings of the erasure steps", sha256 = "1eca321dab0251a8d0813af6fad833c6938b3875ad6ebba50f32d2b86fc2d6df" }, { path = "docs/contracts/vault.md", section = "cargo-mutants", sha256 = "4231a67be2f2096c0491367ab45e0344218ad4958962b128d1de36f9127b8695" }]
checks = [{ command = "cargo mutants --in-diff", by = "local" }, { command = "python3 -B tools/make_vault_vectors.py --check", by = "local" }]
captured = [
  { run = "49598875291", job = "rust" },
  { run = "49598875291", job = "vectors" },
  { run = "49598875291", job = "scan" },
  { run = "49598875291", job = "macos" },
]
```
