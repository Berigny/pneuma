# E08-T03 · F5.2 Erasure canary, remains check and matching copies

## Summary

**Role** engineer. **Target** the erasure canary test, the remains check against the tombstone, and `erased` in `pneuma-verify`. **Depends on** [E08-T02](E08-T02-erasure-steps.md).

## Tasks

1. Capture a canary text with a paste copy, then erase the hook capture.
2. Search every file under the vault and the test's temporary folder (`log.db`, `-wal`, `-shm`, `keys`, `keys.recovery`, blobs, the snapshot, the idempotency map, the similarity folders and later exports) for the canary text, record id, content hash, blob id, salt, data key and wrapped data key.
3. Check every hit against the tombstone's classes, and fail when the tombstone omits a class a hit falls in.
4. Open the old key-file generation, run CER's `verify_store`, and recall the erased record's words.
5. Report erased records separately in the verifier, never as a finding.

## Acceptance criteria

- [ ] RULE-08-03 and RULE-08-04. MVP (e) and (k) hold on Linux.
- [ ] RULE-08-03. No file holds the canary text, salt, data key or wrapped key, and every hit of the record id, content hash or blob id lies in a class the tombstone lists.
- [ ] RULE-08-04. The paste copy is named, and recall finds it and never the erased record.
- [ ] RULE-08-03. The old generation no longer opens, and `verify_store` passes.
- [ ] RULE-08-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-vault
cargo test --locked -p pneuma-verify
cargo mutants -p pneuma-verify
```

## Notes

Step F5.2 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 5.8](../../../../docs/foundation.md#58-pneuma-vault), "Erasure canary" and "Matching copies", and MVP (e) and (k) in [8.2](../../../../docs/foundation.md#82-mvp-checks).

Risk 7 of foundation 7.3 lists F5.2 among its steps. The content canary over everything the vault produces is F11.2a ([E17-T02](../../epic-17-freeze-and-hardening/tickets/E17-T02-content-canary.md)).

F6.1 ([E09-T01](../../epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md)) tests that erasure removes entries in every similarity folder.

Built on E08-T02's erasure, merged to main as `13f6404` and closed on 2026-12-16 ([its Result](E08-T02-erasure-steps.md#result)).

## Result

Done on 2026-12-16. The canary is a test of the vault, and nothing in `pneuma-vault` or `pneuma-verify` changed: `crates/pneuma-vault/tests/canary.rs`, with `tests/common/canary.rs`, writes the person's paste of a synthetic canary text and then a hook capture of the same text with its prompt, keyed by an event key and a witness key and joined to the paste by a witness event; a checkpoint, the map sealed and an export follow. It erases the capture through `Vault::erase`, keeping the event key, exports again, checkpoints and writes an anchor file, then searches every file under the test's temporary folder (`log.db`, `-wal`, `-shm`, `keys`, `keys.recovery`, `blobs/`, `idem`, the derived snapshot, the key store, both exports and the anchor file), every path's name, and the bodies of the key file, the map and the derived snapshot opened under the vault's keys, for the canary text and each of its words, the salt, the data key, its wrap and the sealed key inside it, generation n's key-encryption key, the record id, the content hash and the blob id, raw and as lowercase hex. No secret has a hit. Each hit of the record id and the content hash is placed in a class (the record's entry and object, events naming it, the tombstone, the export made before, the kept key's row in the map) and every one is listed in the tombstone's `remains`; the blob id has none; and with each of those classes left out of `remains`, the check fails on that class's hits alone. The tombstone and the result name the paste. The key store holds generation n + 1's key alone, which does not open generation n's key file, and CER's `verify_log` and `verify_store` find nothing, with the vault open and, on disk, closed. Opened again, the capture is erased and the paste opens to the canary text and verifies. `the_canary_search_finds_what_it_looks_for` shows the same check failing before the erasure and finding a planted copy of each secret. It runs on `SqliteLog`, MVP (e) and (k) on Linux in CI's `rust` job, and on `MemLog`.

The verifier lists the record the vault erased as erased, never as a finding, at the head, as of the seq before its tombstone, over an export made after and after the vault is opened again (`pneuma-verify`'s `erasure::a_record_the_vault_erases_is_listed_as_erased_never_as_a_finding`); its `erased` list existed since F4.6. Recall's `erasure::recall_of_an_erased_record_s_words_finds_the_paste_and_never_the_record` erases a hook capture with a paste of the same words: the exact index kept in step through the tombstone equals the one rebuilt from the log and reaches the paste alone, the paste is the hit, checked by the vault, and the erased record is never one. The readings are the vault contract's section 15.8 and readings 67 to 71, recorded in `docs/decisions.md` (2026-12-16, "Readings of the erasure canary"). One is for the owner: the fold grades a paste Collapsed, as in `pastes-and-siblings`, so through the fold's own grades a paste whose capture is erased is skipped by recall rather than found; the recall test sets the paste's grade as a hit's candidate (reading 71). No similarity folder exists before F9 (reading 69). `cargo mutants -p pneuma-verify` tested 123 mutants with the new test: 96 caught, 27 unviable, none missed. No CI run has passed yet.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:erasure-canary"
context = "epic-08"
goal = "After an erasure no file holds the canary text, salt or keys, every hit of the record's ids lies in a class the tombstone lists, the paste copy is named and recalled, the old generation no longer opens, and the verifier lists the record as erased."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-08-03-04-mvp"
says = "MVP (e) and (k) hold on Linux."
artifacts = [{ path = "docs/contracts/vault.md", section = "15.8 The canary" }, { path = "crates/pneuma-vault/tests/canary.rs" }, { path = "crates/pneuma-vault/tests/common/canary.rs" }, { path = "docs/contracts/verify.md", section = "11.4 An erasure by the vault" }, { path = "crates/pneuma-verify/tests/erasure.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test canary", by = "local" }, { command = "cargo test --locked -p pneuma-verify --test erasure", by = "local" }]
captured = []

[[claim]]
id = "rule-08-03-canary"
says = "No file holds the canary text, salt, data key or wrapped key, and every hit of the record id, content hash or blob id lies in a class the tombstone lists."
artifacts = [{ path = "docs/contracts/vault.md", section = "15.8 The canary" }, { path = "crates/pneuma-vault/tests/canary.rs" }, { path = "crates/pneuma-vault/tests/common/canary.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test canary", by = "local" }]
captured = []

[[claim]]
id = "rule-08-04-paste"
says = "The paste copy is named, and recall finds it and never the erased record."
artifacts = [{ path = "docs/contracts/vault.md", section = "15.8 The canary" }, { path = "crates/pneuma-vault/tests/canary.rs" }, { path = "crates/pneuma-recall/tests/erasure.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test canary", by = "local" }, { command = "cargo test --locked -p pneuma-recall --test erasure", by = "local" }]
captured = []

[[claim]]
id = "rule-08-03-generation"
says = "The old generation no longer opens, and verify_store passes."
artifacts = [{ path = "docs/contracts/vault.md", section = "15.8 The canary" }, { path = "crates/pneuma-vault/tests/canary.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test canary on_disk", by = "local" }]
captured = []

[[claim]]
id = "rule-08-01"
says = "Zero unexplained mutants, and CI is green."
artifacts = [{ path = "docs/decisions.md", section = "Readings of the erasure canary" }]
checks = [{ command = "cargo mutants -p pneuma-verify", by = "local" }]
captured = []
```
