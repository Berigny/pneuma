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

- [ ] RULE-08-08. In `restore-after-erase`, opening the restored backup with the later anchor leaves no file holding the canary, the data key or the wrapped key, and writes one `erasure-reapplied` event per listed tombstone before any read.
- [ ] RULE-08-08. Opening it without the anchor reads, and says the restore cannot be checked.
- [ ] RULE-08-03 and RULE-08-05. The erasure canary and the anchor checks still pass, on MemLog and SqliteLog.
- [ ] RULE-08-01. Zero unexplained mutants, CI is green, and the anchor format's change is recorded in `docs/decisions.md`.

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

Done on 2026-12-16. The anchor file is now `pneuma-anchor/1`: it adds `tombstones`, every erasure tombstone its checkpoint covers in seq order, each with its seq, id, entry, object and the inclusion proof of its entry against the signed root, so `signed_by()` checks each offline and an edit fails as `signature`; `pneuma-anchor/0` is still read and lists nothing. The new `crates/pneuma-vault/src/reapply.rs` adds `Vault::open_with_anchor_file`, which, after the key file is opened and before the log is read into memory, compares the log with the file: a log whose head ends before the file's size, or which lacks a listed tombstone, is behind, and each listed tombstone whose record the log holds as a blob record is re-applied in seq order through the erasure's own six steps, then one batch of the tombstone, written again byte for byte, and a new `erasure-reapplied` event naming it (the profile's 23rd kind, `schemas/pneuma/erasure-reapplied@1.json`). `RestoreCheck` says `Checked`, `Behind` with what was re-applied, or `Unchecked` with why: no file, a foreign or edited file, a `pneuma-anchor/0` file, or one older than the log's last erasure. Re-applying leaves the rolled-back notice, a `size` or `root` mismatch, at every later open. `tests/restore.rs` checks the list, the re-application before any read with the canary search clean, the unchecked cases, a stop at each step and a partial backup, on `SqliteLog`; the canary and anchor tests pass on both logs with the list in the file. The scenario runner adds `backup`, `anchor` and `restore` steps, and `crates/pneuma-synth/scenarios/restore-after-erase.json`, which `tests/restore_after_erase.rs` plays on `SqliteLog`, backs up, erases, writes the anchor file, restores the backup with it and then with none. The Python reference builds the anchor cases A25-A42 and synth forms F14-F17 first. The ticket's verification line `--test scenarios -- restore-after-erase` names no target; the scenario's test is `cargo test --locked -p pneuma-synth --test restore_after_erase`. The readings are the vault contract's section 17 and readings 72 to 79, the synth contract's sections 4.10 and 6.4 and reading 35, and `docs/decisions.md` (2026-12-16, "Readings of erasure across a restore") records the anchor format's change. `cargo mutants --in-diff` over the change found 146 mutants, 88 caught, 53 unviable and 5 missed; the vault contract's "Mutants" gives each miss and what now kills it, two new anchor cases A41 and A42 and a restore test, and one equivalent removed. The hand list adds one mutant, the re-application run after the log is read, which is killed. No CI run has passed yet.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:erasure-survives-restore"
context = "epic-08"
goal = "A restore from a pre-erasure backup re-applies each erasure the anchor lists before reading, and says when it cannot check."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-08-08-reapplied"
says = "In restore-after-erase, opening the restored backup with the later anchor leaves no file holding the canary, the data key or the wrapped key, and writes one erasure-reapplied event per listed tombstone before any read."
artifacts = [{ path = "docs/design.md", section = "Writing" }, { path = "docs/contracts/vault.md", section = "17.3 Re-applying an erasure" }, { path = "crates/pneuma-vault/src/reapply.rs" }, { path = "crates/pneuma-vault/tests/restore.rs" }, { path = "crates/pneuma-synth/tests/restore_after_erase.rs" }, { path = "crates/pneuma-synth/scenarios/restore-after-erase.json" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test restore", by = "local" }, { command = "cargo test --locked -p pneuma-synth --test restore_after_erase", by = "local" }]
captured = []

[[claim]]
id = "rule-08-08-unchecked"
says = "Opening it without the anchor reads, and says the restore cannot be checked."
artifacts = [{ path = "docs/design.md", section = "Writing" }, { path = "docs/contracts/vault.md", section = "17.4 What it says" }, { path = "crates/pneuma-vault/tests/restore.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test restore", by = "local" }, { command = "cargo test --locked -p pneuma-synth --test restore_after_erase", by = "local" }]
captured = []

[[claim]]
id = "canary-holds"
says = "The erasure canary and the anchor checks still pass, on MemLog and SqliteLog."
artifacts = [{ path = "docs/contracts/vault.md", section = "14.2 The anchor file `pneuma-anchor/1`" }, { path = "spikes/vectors/vault/anchor-file.json" }, { path = "crates/pneuma-vault/tests/canary.rs" }, { path = "crates/pneuma-vault/tests/anchor_file.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test canary --test anchor_file --test vectors", by = "local" }, { command = "python3 -B tools/make_vault_vectors.py --check", by = "local" }]
captured = []

[[claim]]
id = "rule-08-01"
says = "Zero unexplained mutants, CI is green, and the anchor format's change is recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Readings of erasure across a restore" }, { path = "docs/contracts/vault.md", section = "cargo-mutants" }]
checks = [{ command = "cargo mutants --in-diff", by = "local" }, { command = "python3 -B tools/hand_mutants.py", by = "local" }]
captured = []
```
