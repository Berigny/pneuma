# E09-T05 · Batch the vault's syncs

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Unpinned until the ticket closes. At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:batch-vault-syncs"
context = "epic-09"
goal = "A capture batch flushes the vault's own files once per batch rather than once per record, with no receipt before its bytes are durable, and the batch is measured again on the owner's Mac against gate C's 250 ms. Origin: E20-T01's Result, where the vault's own syncs were about 150 ms of a 300 ms batch at p95, and the owner's choice of 2026-12-17, 'Batch the vault's syncs'."
commit = "bc295c3d57ceaa7b8ca0244d84c2d073b56e51db"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-08-once-per-batch"
says = "A capture batch hands each blob file, each blob record's folder and blobs/ to the drive once, and flushes the vault's own files in full twice, the key file's temporary file and the vault folder, whatever its number of blobs, where it flushed each blob three times; when no data key is new, blobs/ takes the one full flush."
artifacts = [{ path = "crates/pneuma-vault/src/vault.rs", sha256 = "e0f15bba93d99e16a537bad0dce3cdc8af773902d912f0cfbac38a4c0ac2c431" },
             { path = "crates/pneuma-vault/src/durable.rs", sha256 = "19ce5681cebc10249071ebd31b9017b7411e6b95834a6284bee4922c5ba289d6" },
             { path = "crates/pneuma-vault/Cargo.toml", sha256 = "bf9ba5ef8b7662d1e57612a8d19d5f445e5d8c470f27f89135a53acaaba0521d" },
             { path = "crates/pneuma-vault/tests/writes.rs", sha256 = "dfcfa7974f0ff4d4cc89beba7e809de541534727caef010486949b9f8ea1b00f" },
             { path = "crates/pneuma-vault/tests/common/writes.rs", sha256 = "75247f8f63180a4cd6060ac93bbf3399958d7435f09e21c2c85ca68574f905d8" },
             { path = "docs/contracts/vault.md", section = "8.4 Durable after commit", sha256 = "663eb40a5c0fd65a83c9806cd169b626bea04a3b00958c5be13f5297ae0abe5b" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test writes", by = "local" }]
captured = [{ run = "50061043531", job = "rust" }, { run = "50061043531", job = "macos" }]

[[claim]]
id = "rule-09-08-no-early-receipt"
says = "No receipt goes out before the batch's bytes are durable: through the counting seam, every write-out and full flush of the batch's blobs, folders and key file comes before its commit, the last of them a full flush, and on SqliteLog the write-ahead log's sync comes after the commit and last; a write-out or a full flush the system refuses gives no receipt and no entry."
artifacts = [{ path = "crates/pneuma-vault/src/vault.rs", sha256 = "e0f15bba93d99e16a537bad0dce3cdc8af773902d912f0cfbac38a4c0ac2c431" },
             { path = "crates/pneuma-vault/tests/writes.rs", sha256 = "dfcfa7974f0ff4d4cc89beba7e809de541534727caef010486949b9f8ea1b00f" },
             { path = "crates/pneuma-vault/tests/custody.rs", sha256 = "65fa33d80debee67ad787e44505322d00a6dfc63ac14be4716781c7477a8c0b9" },
             { path = "docs/contracts/vault.md", section = "8.7 Tests", sha256 = "8389b623e8690910eafc9938c225b4eee9b442443d8efb68a307e7b2f4054419" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test writes --test custody", by = "local" }]
captured = [{ run = "50061043531", job = "rust" }, { run = "50061043531", job = "macos" }]

[[claim]]
id = "rule-09-08-crash-and-custody"
says = "The vault's crash, fault-point, retry, sweep and custody tests pass on MemLog and SqliteLog with the batched syncs, and vault.md gives the rule and its reading."
artifacts = [{ path = "docs/contracts/vault.md", section = "Readings", sha256 = "923daddb57ab901cfb3d9395ff50991ac110b1112a5633e085b52b311c204e24" },
             { path = "docs/contracts/vault.md", section = "5.2 Durable writes", sha256 = "c1f099ea8ee74ea8b98c0b9c09d6614e95313d97c2828737b6f01820a2b64897" },
             { path = "crates/pneuma-vault/src/custody.rs", sha256 = "0c3d697cb1e129d127e5c5c099759517ccf5bd852eee33d321e65e3a187773fe" }]
checks = [{ command = "cargo test --locked -p pneuma-vault", by = "local" },
          { command = "cargo test --locked --release -p pneuma-vault", by = "local" }]
captured = [{ run = "50061043531", job = "rust" }, { run = "50061043531", job = "macos" }, { run = "50061043531", job = "no-network" }]

[[claim]]
id = "rule-09-08-store-unchanged"
says = "No file of the four store crates or evidence/ changes, and pneuma-evidence's provenance test passes."
artifacts = [{ path = "crates/pneuma-evidence/tests/provenance.rs", sha256 = "ec2cb0224fe82db9598e2a96b9f172fbbf6dd95097a8f6f90e8850922c7a1946" },
             { path = "evidence/SHA256SUMS", sha256 = "4eed0e65c76af6156205e2824c609ebb40d9d667b4bccbe2d09f427ac6f8d638" }]
checks = [{ command = "git diff --exit-code origin/main -- crates/pneuma-evidence crates/pneuma-coordinate crates/pneuma-log crates/pneuma-store evidence", by = "local" },
          { command = "cargo test --locked -p pneuma-evidence --test provenance", by = "local" }]
captured = [{ run = "50061043531", job = "rust" }]

[[claim]]
id = "rule-09-08-mac-timings"
says = "The capture batch is measured again on the owner's Mac with pneuma-flush-cost in release builds, flush on and off, three runs each under E20-T01's quiet-machine rule, and its median and p95 are recorded against gate C's 250 ms beside the same runs before the change, with the machine, the loads, the macOS version and the revisions."
artifacts = [{ path = "crates/pneuma-synth/src/flush.rs", sha256 = "09ac443d38f752cd64b67aaa5723fabdc6a93aab23f00497965577b63537c85c" },
             { path = "crates/pneuma-synth/tests/flush.rs", sha256 = "727ef7e1558b3c83d56ebcaac19952acc9d8ee0cd114b522eb731ebece46da52" },
             { path = "docs/contracts/synth.md", section = "9. The flush cost", sha256 = "493e89ca52bffda7df1be6278a409f390e687935fad521f61ea3941a114359c4" },
             { path = "development/epics/epic-09-scale-and-gate-c/tickets/E09-T05-batch-vault-syncs.md", section = "Result", sha256 = "ba00aad7b7d707ac6fed8e2d55ce4cc70e73976e2b70d4e1abb48972b4ca232f" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test flush", by = "local" },
          { command = "target/release/pneuma-flush-cost --root <new folder> --flush off, then --flush on, three times each, before and after", by = "local" }]
captured = [{ run = "50061043531", job = "rust" }]

[[claim]]
id = "rule-09-01-ci-mutants-readings"
says = "CI is green, cargo mutants over the change finds no unexplained mutant, and the readings are recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Readings of the batched syncs", sha256 = "ede8553187b5d89e593222d4952d2e49bc639ee4545c8f32845e24aabdbff19e" },
             { path = ".cargo/mutants.toml", sha256 = "8b5221a0ec720c03cc861a0619b6d72591a91f48a60a26e054230344f8490ef0" }]
checks = [{ command = "cargo mutants --in-diff <diff of the change>", by = "local" }]
captured = [{ run = "50061043531", job = "rust" }, { run = "50061043531", job = "macos" }, { run = "50061043531", job = "scan" }, { run = "50061043531", job = "deny" }, { run = "50061043531", job = "msrv" }, { run = "50061043531", job = "purity" }, { run = "50061043531", job = "vectors" }, { run = "50061043531", job = "no-network" }, { run = "50061043531", job = "node" }]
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

- [x] RULE-09-08. A capture batch flushes the vault's own files once per batch, not once per record: each blob file and touched folder is handed to the drive once, and the key file is flushed when it changes.
- [x] RULE-09-08. No receipt goes out before the batch's bytes are durable, as the counting seam shows: the syncs per batch, and the order of each against the commit and the receipt.
- [x] RULE-09-08. The vault's crash, retry and custody tests pass on `MemLog` and `SqliteLog`, and vault.md gives the new rule and its reading.
- [x] RULE-09-08. No file of the four store crates or `evidence/` changes, and `pneuma-evidence`'s `provenance` test passes.
- [x] RULE-09-08. The batch's median and p95 on the owner's Mac, flush on and off, three runs each, are recorded against gate C's 250 ms, from release builds, with the machine, the loads, the macOS version and the revision.
- [x] RULE-09-01. CI is green, there are zero unexplained mutants in the change, and its readings are in `docs/decisions.md`.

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

Built and measured on 2026-12-17 on the owner's Mac, on the branch `e09-t05-batch-vault-syncs` cut from main at `e3f8ee7`; the code measured is `bead15e`. No CI run has passed on it yet; the close cites one. The plan's `batch-vault-syncs` task is not completed here, and nothing is ticked.

**What changed (tasks 1 to 3).** A capture batch no longer flushes each blob three times. Each new blob file is written to its temporary name, handed to the drive with `write_out` and renamed; then each blob record's folder, in batch order, and `blobs/` are handed to the drive once for the batch; then the key file is written with its two full flushes, its temporary file's and the vault folder's, which flush the drive's cache once for everything handed on before them. Only then does the batch commit, and only after the log's own full flush, unchanged, are the receipts returned. When no data key is new, as in a retry after the key file was written, `blobs/` takes the full flush. `write_out` is plain `fsync`: on a Mac through `rustix`'s safe call, the vault's one new dependency, on Apple targets only, already in the lock through `tempfile`; on Linux std's `fsync`. The durability seam gains `write_out`, which a seam that does not tell the two apart syncs. A capture of n blobs now makes 2n + 1 write-outs and three full flushes, the log's last, where it made 3n + 3 full flushes. Rotation, erasure, the sweep, the map's file, exports and the anchor file keep their full flushes. The rule and its reading are vault.md sections 5.2, 8.1 and 8.4 and reading 82, and the plan's readings are in `docs/decisions.md`, 2026-12-17, "Readings of the batched syncs"; foundation 3.2 and 4.3 list the new dependency.

**Tests (task 2).** Through the counting seam, in `tests/writes.rs`, each on `MemLog` and `SqliteLog`:

- `a_capture_hands_each_blob_and_folder_to_the_drive_once_and_flushes_twice`: captures of one, two and four blobs give exactly section 8.4's syncs in order, 2n + 1 write-outs and two full flushes of the vault's own files, then the log; after a stop at `KeysWritten`, the same batch hands its folders on again and flushes `blobs/` in full.
- `no_receipt_before_the_batch_s_blobs_folders_and_keys_are_flushed`: a seam that reads the log's head from a fresh reader at every call shows each write-out and full flush of the batch's own files before its commit, the last of them a full flush, and on `SqliteLog` the log's sync after the commit and last; a write-out, and a full flush, that the system refuses give `io`, no receipt and no entry, and the same batch then succeeds.
- `a_seam_that_does_not_tell_the_two_apart_syncs_each_write_out`: a seam with no `write_out` of its own syncs each, in the same order.

`sync_durable_runs_after_every_commit_and_before_any_receipt`, `a_memory_log_syncs_its_blobs_and_key_file_only` and `retries_succeed_only_on_identical_bytes` now check the exact syncs of section 8.4. `custody::write_out_is_fsync_without_the_full_flush` reads `write_out`'s call from the system's errors: on this Mac it takes `/dev/null` and refuses a pipe with EINVAL, as `fsync` does and `F_FULLFSYNC` does not. The fault-point, crash, sweep, retry, rotation, erasure, restore and custody tests pass unchanged on both logs.

**The meter (task 4).** `FlushMeter` counts write-outs apart from full flushes and times each, and the output is `pneuma-flush-cost/1`, with `outs` and `outs_us` beside the counts and times of `/0` ([synth.md](../../../../docs/contracts/synth.md), section 9).

**The machine.** MacBook Pro (MacBookPro16,1): Intel Core i9-9880H at 2.30 GHz, 16 GiB. macOS 26.5.2 (25F84). The disk is the internal 1 TB SSD, APFS; its data volume had 4.5 GiB free of 932 GiB, about 100% full. rustc 1.100.1, the pin. Each run started only when the 1-minute load average was below 2 and no cargo, rustc or cargo-mutants process ran. The loads at the twelve starts, in the order run, were 1.97, 1.78, 1.98, 1.97, 1.82, 1.83, 1.87, 1.94, 1.94, 1.92, 1.95 and 1.79. Through most runs a Python test process of another checkout used one core.

**How (task 4).** The same as E20-T01: `pneuma-flush-cost` on the 2,000-record vault from seed 193 on `SqliteLog`, through the runner's capturer, 2,002 records in 408 capture batches, each run in a new folder under a temporary directory that was deleted afterwards (8.6 MB each). Both binaries were built with `cargo build --locked --release -p pneuma-synth --bin pneuma-flush-cost` at the pin: before, from `origin/main` at `e3f8ee7`; after, from `bead15e`. The runs went in three rounds, each round before then after, stubbed then flushed, so the two compare under the same load. Each output is the one-line JSON of synth section 9; the table gives its numbers in milliseconds, rounded from its whole microseconds.

| Per capture batch, ms, median / p95 | Before, run 1 | Run 2 | Run 3 | After, run 1 | Run 2 | Run 3 |
|---|---|---|---|---|---|---|
| Write, flush stubbed out | 23.3 / 62.3 | 23.1 / 62.9 | 24.4 / 65.4 | 22.6 / 63.4 | 22.3 / 64.0 | 23.8 / 67.9 |
| **Write, flush on** | 198.6 / 278.2 | 196.4 / 273.5 | 198.9 / 283.3 | 81.6 / 122.2 | 79.9 / 121.7 | 86.9 / 138.2 |
| All of the batch's syncs | 170.0 / 227.4 | 170.0 / 230.0 | 170.4 / 228.6 | 57.4 / 58.9 | 57.0 / 58.9 | 57.2 / 58.9 |
| `store/log.db-wal`, one full flush | 18.8 / 19.6 | 18.9 / 22.9 | 18.9 / 23.1 | 18.8 / 19.6 | 18.7 / 19.6 | 18.8 / 19.5 |
| The vault's full flushes | 151.2 / 208.7 | 150.9 / 210.7 | 151.5 / 209.8 | 38.3 / 39.5 | 37.9 / 39.2 | 38.0 / 39.5 |
| The vault's write-outs | none | none | none | 0.3 / 0.6 | 0.3 / 0.6 | 0.4 / 0.6 |
| Largest write, stubbed / on | 88.6 / 326.7 | 86.6 / 355.0 | 106.5 / 357.0 | 89.1 / 148.0 | 89.2 / 170.1 | 99.0 / 174.8 |
| Whole run, stubbed / on, s | 21.1 / 91.6 | 20.6 / 93.6 | 21.3 / 95.3 | 21.2 / 44.8 | 20.6 / 44.2 | 21.8 / 50.8 |

Per batch, before: 9 full flushes at the median and 12 at p95 and at most (3,291 of the vault's and 408 of the log's in all). After: 3 full flushes in every batch (816 of the vault's, two per batch, and 408 of the log's), and 5 write-outs at the median and 7 at p95 and at most (2,058 in all). Every run exited 0: each batch synced the write-ahead log once.

**Against gate C's 250 ms (task 5).** With the flush on, a capture batch now takes about 80 to 87 ms at the median and 122 to 138 ms at p95 on this Mac, against 196 to 199 ms and 274 to 283 ms before; the largest batch is 148 to 175 ms. The flush costs about 57 ms per batch, three full flushes of about 19 ms, where it cost about 170 ms at the median and 230 ms at p95; the write-outs cost under 1 ms. The stubbed writes are the same before and after, so the change moved only the flush. A capture batch alone is therefore within the capture wait's 250 ms at p95 on this Mac, with about 110 ms to spare. This is the batch alone: gate C's capture wait is measured during an idle batch, and on the Linux runner it is beyond its limit for the fold's cost at 4,000 records and more ([decisions](../../../../docs/decisions.md), 2026-12-17, "Gate C"), which this ticket does not change. Whether gate C needs an amendment on a Mac is the owner's choice, and none is chosen here. The 300 ms of E20-T01 before the change is 274 to 283 ms here; the shared machine's load differs between the two days.

**Not changed.** `git diff --exit-code e3f8ee7 -- crates/pneuma-evidence crates/pneuma-coordinate crates/pneuma-log crates/pneuma-store evidence` is empty, and the store's own flush of `store/log.db-wal` is as it was.

**Plans checked.** `plan_walk.py --no-hence --strict` passes on Epics 07, 08, 09 and 20. Comparing every pinned artifact of their records at `e3f8ee7` and at the branch, one claim newly breaks: E20-T01's `rule-20-02-cost`, whose pins on `crates/pneuma-synth/src/flush.rs`, `crates/pneuma-synth/src/bin/pneuma-flush-cost.rs`, `crates/pneuma-synth/tests/flush.rs`, `crates/pneuma-vault/tests/custody.rs`, synth.md section 9 and vault.md section 5.3 this ticket changes: the meter counts write-outs, the custody test reads `write_out`'s call, and the two sections say so. Its Result and timings stand as the record of what ran before the change. Every other claim of the four plans that held at `e3f8ee7` holds. Across every plan, two more claims newly break, both of [E43-T02](../../epic-43-own-evidence-store/tickets/E43-T02-retire-cer.md), through files this ticket changes: `rule-43-05-tests` pins `crates/pneuma-vault/Cargo.toml`, which gains `rustix`, and `rule-43-05-docs` pins the whole of `docs/foundation.md`, whose dependency rules and list (sections 3.2 and 4.3) and "Durable on macOS" now name it.

| Check | Outcome |
|---|---|
| `sw_vers -productVersion` | 26.5.2 |
| `git diff --exit-code e3f8ee7 -- crates/pneuma-evidence crates/pneuma-coordinate crates/pneuma-log crates/pneuma-store evidence` | empty |
| `cargo test --locked -p pneuma-evidence --test provenance` | 2 passed |
| `cargo test --workspace --locked`, debug | 1,343 passed, 2 ignored, 0 failed |
| `cargo test --locked --release -p pneuma-vault` | 134 passed, 0 failed |
| `cargo test --locked -p pneuma-synth --test flush` | 9 passed |
| `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| `cargo deny --locked check licenses bans sources` | ok, with `rustix` on Apple targets |
| `pneuma-scan` leak, primes, deletes, purity and deps; commits over `origin/main..HEAD` | no findings |
| `python3 -I tools/check_workflow.py` | pass |
| `spl_lint.py --root .` on every plan; `hence plan validate --strict` on Epic 09's plan, Hence 0.7.0 | 40 plans, 0 errors; valid |
| `plan_walk.py --no-hence --offline --strict` on every plan; `plan_walk.py --no-hence --strict` on Epics 07, 08, 09 and 20 | exit 0 |
| `cargo mutants --in-diff <diff from e3f8ee7>`, `-j 2`: `pneuma-vault` against `--test writes --test custody --lib`, `pneuma-synth` against `--test flush` | 17 mutants: 14 caught, 3 unviable; 11 mutants: 11 caught; none missed or timed out |

Not run here: the `msrv` and `deny` jobs' advisories, the Linux jobs and the `macos` job, which CI runs; `write_out`'s Linux branch is std's `fsync` and is compiled only there.

Only the runs on this Mac support the timings (claim `rule-09-08-mac-timings`). The vault's tests, the flush tests and `provenance` run in CI's `rust` and `macos` jobs, which the close can cite.

## Closed

**Closed on 2026-12-18.** Put on main as `7a8e592` with no pull request, as the owner asked. Main's CI run on it failed the `deny` and `macos` jobs because the thin MCP spike's and the keychain probe's lock files lacked the vault's new `rustix` edge; `bc295c3` added that one line to each, and CI run 50061043531 passed 10 of 10 jobs. The record is pinned at `bc295c3`. The timings rest on the owner's Mac run recorded in the Result, and the mutants on the local `cargo mutants --in-diff` run, which no CI job repeats. The owner has yet to confirm the `rustix` dependency. The plan's task `batch-vault-syncs` is complete.
