# E09-T05 · Batch the vault's syncs

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Unpinned until the ticket closes. At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:batch-vault-syncs"
context = "epic-09"
goal = "A capture batch flushes the vault's own files once per batch rather than once per record, with no receipt before its bytes are durable, and the batch is measured again on the owner's Mac against gate C's 250 ms. Origin: E20-T01's Result, where the vault's own syncs were about 150 ms of a 300 ms batch at p95, and the owner's choice of 2026-12-17, 'Batch the vault's syncs'."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-08-once-per-batch"
says = "A capture batch hands each blob file, each blob record's folder and blobs/ to the drive once, and flushes the vault's own files in full twice, the key file's temporary file and the vault folder, whatever its number of blobs, where it flushed each blob three times; when no data key is new, blobs/ takes the one full flush."
artifacts = [{ path = "crates/pneuma-vault/src/vault.rs" },
             { path = "crates/pneuma-vault/src/durable.rs" },
             { path = "crates/pneuma-vault/Cargo.toml" },
             { path = "crates/pneuma-vault/tests/writes.rs" },
             { path = "crates/pneuma-vault/tests/common/writes.rs" },
             { path = "docs/contracts/vault.md", section = "8.4 Durable after commit" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test writes", by = "local" }]
captured = []

[[claim]]
id = "rule-09-08-no-early-receipt"
says = "No receipt goes out before the batch's bytes are durable: through the counting seam, every write-out and full flush of the batch's blobs, folders and key file comes before its commit, the last of them a full flush, and on SqliteLog the write-ahead log's sync comes after the commit and last; a write-out or a full flush the system refuses gives no receipt and no entry."
artifacts = [{ path = "crates/pneuma-vault/src/vault.rs" },
             { path = "crates/pneuma-vault/tests/writes.rs" },
             { path = "crates/pneuma-vault/tests/custody.rs" },
             { path = "docs/contracts/vault.md", section = "8.7 Tests" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test writes --test custody", by = "local" }]
captured = []

[[claim]]
id = "rule-09-08-crash-and-custody"
says = "The vault's crash, fault-point, retry, sweep and custody tests pass on MemLog and SqliteLog with the batched syncs, and vault.md gives the rule and its reading."
artifacts = [{ path = "docs/contracts/vault.md", section = "Readings" },
             { path = "docs/contracts/vault.md", section = "5.2 Durable writes" },
             { path = "crates/pneuma-vault/src/custody.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault", by = "local" },
          { command = "cargo test --locked --release -p pneuma-vault", by = "local" }]
captured = []

[[claim]]
id = "rule-09-08-store-unchanged"
says = "No file of the four store crates or evidence/ changes, and pneuma-evidence's provenance test passes."
artifacts = [{ path = "crates/pneuma-evidence/tests/provenance.rs" },
             { path = "evidence/SHA256SUMS" }]
checks = [{ command = "git diff --exit-code origin/main -- crates/pneuma-evidence crates/pneuma-coordinate crates/pneuma-log crates/pneuma-store evidence", by = "local" },
          { command = "cargo test --locked -p pneuma-evidence --test provenance", by = "local" }]
captured = []

[[claim]]
id = "rule-09-08-mac-timings"
says = "The capture batch is measured again on the owner's Mac with pneuma-flush-cost in release builds, flush on and off, three runs each under E20-T01's quiet-machine rule, and its median and p95 are recorded against gate C's 250 ms beside the same runs before the change, with the machine, the loads, the macOS version and the revisions."
artifacts = [{ path = "crates/pneuma-synth/src/flush.rs" },
             { path = "crates/pneuma-synth/tests/flush.rs" },
             { path = "docs/contracts/synth.md", section = "9. The flush cost" },
             { path = "development/epics/epic-09-scale-and-gate-c/tickets/E09-T05-batch-vault-syncs.md", section = "Result" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test flush", by = "local" },
          { command = "target/release/pneuma-flush-cost --root <new folder> --flush off, then --flush on, three times each, before and after", by = "local" }]
captured = []

[[claim]]
id = "rule-09-01-ci-mutants-readings"
says = "CI is green, cargo mutants over the change finds no unexplained mutant, and the readings are recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Readings of the batched syncs" },
             { path = ".cargo/mutants.toml" }]
checks = [{ command = "cargo mutants --in-diff <diff of the change>", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** `pneuma-vault`'s capture batch: one full flush of the vault's own files per batch instead of one per blob, file and folder, with no receipt before its bytes are durable; and the batch timed again on the owner's Mac. **Depends on** [E07-T99](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) and [E08-T99](../../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md); inside this plan it is a root task (`no-deps-batch-vault-syncs`).

**Origin.** [E20-T01](../../epic-20-mac-timings-and-idle/tickets/E20-T01-flush-cost.md) found that on the owner's Mac a capture batch with full flushes takes about 300 ms at p95, past gate C's 250 ms for the capture wait, and that about 150 ms of it is `pneuma-vault` flushing each blob three times (`blobs/`, the file and its folder) and the key file twice, each `F_FULLFSYNC` about 19 ms. The owner chose "Batch the vault's syncs" ([decisions](../../../../docs/decisions.md), 2026-12-17, "Owner's decisions: the Mac flush cost and the signing check"): the vault flushes once per batch rather than once per record, a receipt still goes out only after its bytes are durable, and the store's own flush stays as it is.

## Tasks

1. Change `pneuma-vault`'s capture batch so that each blob file and each touched folder is handed to the drive once per batch and the drive's cache is flushed once with the key file, keeping the rule that no receipt goes out before its bytes are durable.
2. Keep the vault's crash, retry, sweep and custody tests meaningful, and add tests through the counting seam of the syncs per batch and of the order of each sync against the commit and the receipt.
3. Record the rule and its reading in [vault.md](../../../../docs/contracts/vault.md), sections 5.2 and 8.4, and the readings in `docs/decisions.md`.
4. Count write-outs apart in `pneuma-synth`'s flush meter, and measure the batch again on the owner's Mac with `pneuma-flush-cost`, flush on and off, three runs each, under E20-T01's quiet-machine rule, before and after the change.
5. Record the median and p95 per batch against gate C's 250 ms. Choose no amendment of gate C: report.

## Acceptance criteria

- [ ] RULE-09-08. A capture batch flushes the vault's own files once per batch, not once per record: each blob file and touched folder is handed to the drive once, and the key file is flushed when it changes.
- [ ] RULE-09-08. No receipt goes out before the batch's bytes are durable, as the counting seam shows: the syncs per batch, and the order of each against the commit and the receipt.
- [ ] RULE-09-08. The vault's crash, retry and custody tests pass on `MemLog` and `SqliteLog`, and vault.md gives the new rule and its reading.
- [ ] RULE-09-08. No file of the four store crates or `evidence/` changes, and `pneuma-evidence`'s `provenance` test passes.
- [ ] RULE-09-08. The batch's median and p95 on the owner's Mac, flush on and off, three runs each, are recorded against gate C's 250 ms, from release builds, with the machine, the loads, the macOS version and the revision.
- [ ] RULE-09-01. CI is green, there are zero unexplained mutants in the change, and its readings are in `docs/decisions.md`.

## Verification

On the owner's Mac, from the repository root:

```sh
sw_vers
git diff --exit-code origin/main -- crates/pneuma-evidence crates/pneuma-coordinate crates/pneuma-log crates/pneuma-store evidence
cargo test --locked -p pneuma-evidence --test provenance
cargo test --locked -p pneuma-vault
cargo test --locked --release -p pneuma-vault
cargo test --locked -p pneuma-synth --test flush
cargo build --locked --release -p pneuma-synth
```

Then, with the 1-minute load below 2 and no `cargo`, `rustc` or `cargo-mutants` process running, `target/release/pneuma-flush-cost --root <new folder> --flush off` and `--flush on`, three times each, each in a new folder.

## Notes

The full flush and its cost are E20-T01's (question 25 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner)). Gate C's capture wait is in [foundation 5.11](../../../../docs/foundation.md#511-scale-and-timings-gate-c) and gate C's record in [decisions](../../../../docs/decisions.md), 2026-12-17, "Gate C"; its amendment stays the owner's.

The store's four crates and `evidence/` do not change: the store's own flush of `store/log.db-wal` after each commit stays as it is. The rotation, the erasure, the sweep, the map's file, exports and the anchor file keep their full flushes; only a capture batch's blobs are batched.

## Result

Not closed: built and measured here; it waits for a CI run.
