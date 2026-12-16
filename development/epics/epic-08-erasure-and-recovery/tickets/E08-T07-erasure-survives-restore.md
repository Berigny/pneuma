# E08-T07 · Erasure survives a restore

## Summary

**Role** engineer. **Target** the anchor file's tombstone list, the re-apply on open and the `restore-after-erase` scenario in `pneuma-vault`. **Depends on** [E08-T05](E08-T05-erase-one-and-gate-b.md) and [E08-T06](E08-T06-recovery-key.md).

## Tasks

1. Add every erasure tombstone, by seq and id, to the anchor file of [E08-T04](E08-T04-checkpoint-and-export.md). If `pneuma-anchor/0` has shipped, this is `pneuma-anchor/1`; `check_anchor` reads both.
2. On open, compare the log with the newest anchor file the person gives. A log that ends before the anchor's size, or lacks a tombstone it lists, is behind it.
3. Re-apply each missing erasure from its tombstone alone: destroy the blob key, re-wrap the key file, delete the blobs, index rows and similarity entries, and rebuild both indexes. Write an `erasure-reapplied` event naming the tombstone, and read nothing before it is written.
4. Keep the anchor's rolled-back notice: re-applying an erasure does not make the log match the anchor.
5. A vault opened with no anchor file, or with one older than its last erasure, says the restore cannot be checked.
6. Write the `restore-after-erase` scenario: back up, erase, take a fresh anchor, restore the backup and open it with the anchor; then open the same backup with no anchor.

## Acceptance criteria

- [x] RULE-08-08. In `restore-after-erase`, opening the restored backup with the later anchor leaves no file holding the canary, the data key or the wrapped key, and writes one `erasure-reapplied` event per listed tombstone before any read.
- [x] RULE-08-08. Opening it without the anchor reads, and says the restore cannot be checked.
- [x] RULE-08-03 and RULE-08-05. The erasure canary and the anchor checks still pass, on MemLog and SqliteLog.
- [x] RULE-08-01. Zero unexplained mutants, CI is green, and the anchor format's change is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-vault
cargo test --locked -p pneuma-synth --test scenarios -- restore-after-erase
cargo mutants -p pneuma-vault
```

Record the revision and the CI run in the Result, then `HENCE_AGENT=engineer hence task complete erasure-survives-restore development/epics/epic-08-erasure-and-recovery/epic-08-erasure-and-recovery.spl --agent engineer`.

## Notes

Design 6, "Writing", and design 11's backup risk; [decisions](../../../../docs/decisions.md), 2026-12-12, "Erasure survives a restore". Not a foundation step: it comes from the review of the BCP-2026 draft, whose section 3.3 asks that a restore cannot silently bring back erased content.

Crypto-shredding re-wraps the key file, but a backup holds the old one, so without this a restore undoes an erasure unseen. The erase screen's offer of a fresh anchor is the viewer's ([Epic 27](../../epic-27-viewer/README.md)). The scenario's name may change with the scenario format of [E07-T08](../../epic-07-vault-and-spine/tickets/E07-T08-three-turns-spine.md).

## Result

Done on 2026-12-16. The anchor file is now `pneuma-anchor/1`: it adds `tombstones`, every erasure tombstone its checkpoint covers in seq order, each with its seq, id, entry, object and the inclusion proof of its entry against the signed root, so `signed_by()` checks each offline and an edit fails as `signature`; `pneuma-anchor/0` is still read and lists nothing. The new `crates/pneuma-vault/src/reapply.rs` adds `Vault::open_with_anchor_file`, which, after the key file is opened and before the log is read into memory, compares the log with the file: a log whose head ends before the file's size, or which lacks a listed tombstone, is behind, and each listed tombstone whose record the log holds as a blob record is re-applied in seq order through the erasure's own six steps, then one batch of the tombstone, written again byte for byte, and a new `erasure-reapplied` event naming it (the profile's 23rd kind, `schemas/pneuma/erasure-reapplied@1.json`). `RestoreCheck` says `Checked`, `Behind` with what was re-applied, or `Unchecked` with why: no file, a foreign or edited file, a `pneuma-anchor/0` file, or one older than the log's last erasure. Re-applying leaves the rolled-back notice, a `size` or `root` mismatch, at every later open. `tests/restore.rs` checks the list, the re-application before any read with the canary search clean, the unchecked cases, a stop at each step and a partial backup, on `SqliteLog`; the canary and anchor tests pass on both logs with the list in the file. The scenario runner adds `backup`, `anchor` and `restore` steps, and `crates/pneuma-synth/scenarios/restore-after-erase.json`, which `tests/restore_after_erase.rs` plays on `SqliteLog`, backs up, erases, writes the anchor file, restores the backup with it and then with none. The Python reference builds the anchor cases A25-A42 and synth forms F14-F17 first. The ticket's verification line `--test scenarios -- restore-after-erase` names no target; the scenario's test is `cargo test --locked -p pneuma-synth --test restore_after_erase`. The readings are the vault contract's section 17 and readings 72 to 79, the synth contract's sections 4.10 and 6.4 and reading 35, and `docs/decisions.md` (2026-12-16, "Readings of erasure across a restore") records the anchor format's change. `cargo mutants --in-diff` over the change found 146 mutants, 88 caught, 53 unviable and 5 missed; the vault contract's "Mutants" gives each miss and what now kills it, two new anchor cases A41 and A42 and a restore test, and one equivalent removed. The hand list adds one mutant, the re-application run after the log is read, which is killed. No CI run had passed when it was built.

**Closed on 2026-12-16.** Pull request 31's CI and mutants runs passed, after two merges of main that made `erasure-reapplied` the 24th kind, after E14-T06's `session`, and took E08-T08's close. Merged to main as `570d87f`, whose CI run 49741934003 passed 10 of 10 jobs; the record is pinned at that commit. The restore, scenario, canary and anchor claims cite their tests in the `rust` job's `test-report-rust` by name; `rule-08-01` cites the `rust`, `vectors`, `scan`, `macos` and `no-network` jobs whole, and the pull request's mutants run is in its Result above. The plan's task `erasure-survives-restore` is complete.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:erasure-survives-restore"
context = "epic-08"
goal = "A restore from a pre-erasure backup re-applies each erasure the anchor lists before reading, and says when it cannot check."
commit = "570d87fd32a87efec63c131d9dc613a5b00cb17b"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-08-08-reapplied"
says = "In restore-after-erase, opening the restored backup with the later anchor leaves no file holding the canary, the data key or the wrapped key, and writes one erasure-reapplied event per listed tombstone before any read."
artifacts = [{ path = "docs/design.md", section = "Writing", sha256 = "60fd324ee270682e097090cebaf2d28d12be6632322e0199e07d44c9ae9d6f1e" }, { path = "docs/contracts/vault.md", section = "17.3 Re-applying an erasure", sha256 = "997257fc3441b0f5c53a5265e70761df08daa8aa5e49e9aea1b59c40c9c01e47" }, { path = "crates/pneuma-vault/src/reapply.rs", sha256 = "0b8dbecf627766a9b2fdea0791e0f20a4807dfbf2a457ac6e3e47270b8f90842" }, { path = "crates/pneuma-vault/tests/restore.rs", sha256 = "720ca399c840f5e02d7885c49b09a2e4d16524d61550fa3a7aee89aa7e589fbe" }, { path = "crates/pneuma-synth/tests/restore_after_erase.rs", sha256 = "9b0e807772291017a081e0fef0a77e4131147fcdb13beac734402820e2823a42" }, { path = "crates/pneuma-synth/scenarios/restore-after-erase.json", sha256 = "2ee05c9117938e74081412e6bec1f1a8bb3585e46955ebd22b8ec6ada31d00c7" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test restore", by = "local" }, { command = "cargo test --locked -p pneuma-synth --test restore_after_erase", by = "local" }]
captured = [
  { run = "49741934003", job = "rust", test = "pneuma-vault::restore::an_erasure_undone_by_a_restore_is_reapplied_before_any_read", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
  { run = "49741934003", job = "rust", test = "pneuma-vault::restore::a_reapplication_stopped_at_each_step_finishes_when_opened_again_with_the_anchor_file", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
  { run = "49741934003", job = "rust", test = "pneuma-vault::restore::only_erasures_whose_record_the_restored_log_holds_are_reapplied_in_seq_order", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
  { run = "49741934003", job = "rust", test = "pneuma-vault::restore::a_restored_log_holding_every_listed_tombstone_is_behind_only_while_it_ends_before_the_file_s_size", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
  { run = "49741934003", job = "rust", test = "pneuma-synth::restore_after_erase::restore_after_erase_on_sqlite_log", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
]

[[claim]]
id = "rule-08-08-unchecked"
says = "Opening it without the anchor reads, and says the restore cannot be checked."
artifacts = [{ path = "docs/design.md", section = "Writing", sha256 = "60fd324ee270682e097090cebaf2d28d12be6632322e0199e07d44c9ae9d6f1e" }, { path = "docs/contracts/vault.md", section = "17.4 What it says", sha256 = "7435958225d81ef369ff68fbf0d57859800a5f6dae7b1e151f9b29e66074c7c9" }, { path = "crates/pneuma-vault/tests/restore.rs", sha256 = "720ca399c840f5e02d7885c49b09a2e4d16524d61550fa3a7aee89aa7e589fbe" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test restore", by = "local" }, { command = "cargo test --locked -p pneuma-synth --test restore_after_erase", by = "local" }]
captured = [
  { run = "49741934003", job = "rust", test = "pneuma-vault::restore::a_restore_opened_without_an_anchor_file_reads_and_says_it_cannot_be_checked", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
  { run = "49741934003", job = "rust", test = "pneuma-vault::restore::an_anchor_file_older_than_the_last_erasure_or_of_the_first_format_says_unchecked", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
  { run = "49741934003", job = "rust", test = "pneuma-vault::restore::a_foreign_or_edited_anchor_file_is_not_used", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
  { run = "49741934003", job = "rust", test = "pneuma-synth::restore_after_erase::restore_after_erase_on_sqlite_log", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
  { run = "49741934003", job = "rust", test = "pneuma-synth::restore_after_erase::a_restore_needs_a_backup_and_with_last_an_anchor_file", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
]

[[claim]]
id = "canary-holds"
says = "The erasure canary and the anchor checks still pass, on MemLog and SqliteLog."
artifacts = [{ path = "docs/contracts/vault.md", section = "14.2 The anchor file `pneuma-anchor/1`", sha256 = "fa36a970905e59e2c18074bdc4d5c8a545dd5b06e167755fb3deae365c22f343" }, { path = "spikes/vectors/vault/anchor-file.json", sha256 = "917eeaba9aa2bafc66344b607eb0ddf929eac04d7efe1ccf710f089e0b78b6c4" }, { path = "crates/pneuma-vault/tests/canary.rs", sha256 = "0b487d31ec104db44999d1fc86a87013b7ed6730503802852e9e3d38f96368f2" }, { path = "crates/pneuma-vault/tests/anchor_file.rs", sha256 = "d94ed8d1f42f78d5d9f7215569eeb762be1f339a4723810d86af689acba1ec4b" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test canary --test anchor_file --test vectors", by = "local" }, { command = "python3 -B tools/make_vault_vectors.py --check", by = "local" }]
captured = [
  { run = "49741934003", job = "rust", test = "pneuma-vault::canary::the_erasure_canary_leaves_only_listed_traces_in_memory", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
  { run = "49741934003", job = "rust", test = "pneuma-vault::canary::the_erasure_canary_leaves_only_listed_traces_on_disk", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
  { run = "49741934003", job = "rust", test = "pneuma-vault::anchor_file::the_anchor_file_is_the_newest_checkpoint_with_its_signature_line", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
  { run = "49741934003", job = "rust", test = "pneuma-vault::vectors::anchor_file_checks_give_each_vector_s_verdict", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
  { run = "49741934003", job = "rust", test = "pneuma-vault::vectors::anchor_file_refusals_give_their_codes", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
  { run = "49741934003", job = "rust", test = "pneuma-vault::restore::the_anchor_file_lists_each_erasure_tombstone_by_seq_and_id", report = "f95551c5092d492d0069931198b2beb793d920fb963799cff0f7cc5cf82aca1e" },
  { run = "49741934003", job = "vectors" },
]

[[claim]]
id = "rule-08-01"
says = "Zero unexplained mutants, CI is green, and the anchor format's change is recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Readings of erasure across a restore", sha256 = "d4c57e0adeb8f594b44cf8f16f014b6095d81aba66eff81c0561868111a233bb" }, { path = "docs/contracts/vault.md", section = "cargo-mutants", sha256 = "f6e8bbaad5d1cb35ac7b14b9c3b690fa14af844be37e75f44529c9f44f0a0e89" }]
checks = [{ command = "cargo mutants --in-diff", by = "local" }, { command = "python3 -B tools/hand_mutants.py", by = "local" }]
captured = [
  { run = "49741934003", job = "rust" },
  { run = "49741934003", job = "vectors" },
  { run = "49741934003", job = "scan" },
  { run = "49741934003", job = "macos" },
  { run = "49741934003", job = "no-network" },
]
```
