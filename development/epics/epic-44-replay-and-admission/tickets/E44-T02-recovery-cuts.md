# E44-T02 · Prove recovery across each write boundary

## Record

```record
trace = "ticket-walk/0"
subject = "task:recovery-cuts"
context = "epic-44"
goal = "Audit §1.3 and vault contract §§6 and 8. Prove recovery across each write boundary."
commit = "d13246f8ac9dcf0c5d58ea8c613171069d1a85bf"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-44-02"
says = "Every cut recovers idempotently to the contract state or refuses with its specified reason. No acknowledged blob is lost, erased data never reappears and no older key silently takes precedence."
artifacts = [
  { path = "crates/pneuma-vault/src/custody.rs", sha256 = "3a75c6fb9b7b2cd7b21f4cc1432ff9e708b4df3f2ebfef9037b5a78bc10720e6" },
  { path = "crates/pneuma-vault/src/store.rs", sha256 = "6f26b7631ddcc7d60e280f6bdf2a06b8f368851638fd718dcab75995626dcba3" },
  { path = "crates/pneuma-vault/src/sweep.rs", sha256 = "773cb31c9d071e2979879193638af6b6b3646d532cc45714e50f01bcc7ffc690" },
  { path = "crates/pneuma-vault/src/vault.rs", sha256 = "9b91f3022845834078c81b6665bbc6c7a1c853301e1f95de3e5ec13c41f134fa" },
  { path = "crates/pneuma-vault/tests/common/mod.rs", sha256 = "b74f61eaef214cc63f39291f0c63dc0d688f22bf808949e9c4c53c384a8996ac" },
  { path = "crates/pneuma-vault/tests/custody.rs", sha256 = "65fa33d80debee67ad787e44505322d00a6dfc63ac14be4716781c7477a8c0b9" },
  { path = "crates/pneuma-vault/tests/rotation.rs", sha256 = "3a10181df789bf0e9544d7cdda1f5dc67aa57a6e2563de7fe438376818c8d44a" },
  { path = "crates/pneuma-vault/tests/recovery.rs", sha256 = "0c9c4a9fb7560367d837e68db493161613c4644e628d5ff143273b7c59a19436" },
  { path = "crates/pneuma-vault/tests/writes.rs", sha256 = "7196d81677fd8e89b9eccd93b56c54bfd34d67cc408038650565bc94a32405fe" },
  { path = "crates/pneuma-vault/tests/erasure.rs", sha256 = "84d2a7239c239eb9300166be3d5f86c926a568b73d960ae28734b2efea1ad12e" },
  { path = "crates/pneuma-vault/tests/restore.rs", sha256 = "c1a83baad22f8a0c7f9bc0bd2c4211a05b7995c52f4e9b5739a552bc0925a8f0" },
  { path = "crates/pneuma-vault/tests/reads.rs", sha256 = "0f56091a63c922f7e5aa02c12e9e39111d94db9007e4c68320ef846965bea8fb" },
  { path = "docs/contracts/vault.md", section = "6.1 Files and steps", sha256 = "6064cecbc703beda0d728bfca9638e57a9e23c0f8e9ec439fe52f26ce9d92d44" },
  { path = "docs/contracts/vault.md", section = "8.5 The start-up sweep", sha256 = "7e87e73f1f8370bca7111c000d04f4c4f1b3b8821176d86381c7c27d458ac49e" },
  { path = "docs/contracts/vault.md", section = "17.7 Interruption checks for E44-T02", sha256 = "0af697ddb0c561dc2226160dbbb24099de639a7ccd52f06c178edcc3046f1cac" }
]
checks = [
  { command = "python3 -I development/tools/plan_walk.py --no-hence --offline --strict --emit target/plan-sets development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl", by = "local" },
  { command = "cargo test --locked -p pneuma-vault --test rotation --test recovery --test writes --test erasure --test restore", by = "local" },
  { command = "cargo test --locked -p pneuma-vault --test recovery recovery_after_an_unregistered_rotation -- --ignored", by = "local" },
  { command = "cargo test --locked -p pneuma-vault --test writes a_sweep_cut_after_removing_the_orphan_folder_also_drops_its_key -- --ignored", by = "local" },
  { command = "cargo clippy --locked -p pneuma-vault --tests -- -D warnings", by = "local" },
  { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" },
  { command = "cargo test --locked -p pneuma-vault --test reads the_sweep_removes_nothing_while_the_open_time_check_finds_damage", by = "local" },
  { command = "cargo test --locked -p pneuma-vault --test vectors", by = "local" },
  { command = "cargo test --locked -p pneuma-vault --test rotation --test recovery --test writes --test erasure --test restore --test custody", by = "local" },
  { command = "cargo run --locked -p pneuma-scan -- deletes", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --strict development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl", by = "local" },
  { command = "python3 -I development/tools/spl_lint.py --root . development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl", by = "local" },
  { command = "target/debug/pneuma-scan.exe leak", by = "local" },
  { command = "cargo test --locked -p pneuma-vault --test recovery a_capture_refuses_when_the_staged_recovery_copy_cannot_be_removed -- --exact", by = "local" },
  { command = "python3 -B tools/hand_mutants.py --check", by = "local" }
]
captured = [
  { run = "50761977960", job = "rust", test = "pneuma-vault::custody::a_fault_at_each_step_leaves_keys_that_open", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::custody::at_most_two_generations_at_every_step", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::custody::no_key_under_a_backup_path", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::custody::the_previous_key_opens_its_file_until_the_change_ends", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::erasure::a_crash_at_each_erasure_step_leaves_a_vault_that_verifies_in_memory", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::erasure::a_crash_at_each_erasure_step_leaves_a_vault_that_verifies_on_disk", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::reads::the_sweep_removes_nothing_while_the_open_time_check_finds_damage", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::recovery::a_capture_refuses_when_the_staged_recovery_copy_cannot_be_removed", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::recovery::a_restore_at_each_step_of_a_change_opens_the_vault", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::recovery::a_restore_is_refused_and_changes_nothing", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::recovery::a_staging_retirement_cut_before_a_capture_keeps_acknowledged_blobs_recoverable", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::recovery::a_staging_retirement_cut_before_erasure_keeps_the_deleted_key_out_of_restore", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::recovery::recovery_after_an_unregistered_rotation_keeps_a_later_acknowledged_capture", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::recovery::recovery_after_an_unregistered_rotation_keeps_an_erasure_data_key_deleted", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::restore::a_reapplication_stopped_at_each_step_finishes_when_opened_again_with_the_anchor_file", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::restore::a_restore_writes_again_each_withdrawal_and_restore_the_anchor_file_lists", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::rotation::a_crash_at_each_rotation_step_leaves_a_vault_that_opens", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::rotation::a_cut_at_each_rotation_sync_reopens_at_the_expected_generation_twice", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::rotation::a_held_new_generation_that_cannot_open_refuses_twice", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::writes::a_cut_at_each_capture_sync_preserves_acknowledged_blobs_on_two_opens", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::writes::a_fault_at_each_step_of_a_batch_leaves_a_vault_that_opens_and_verifies", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::writes::a_sweep_cut_after_removing_the_orphan_folder_also_drops_its_key", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::writes::the_start_up_sweep_removes_orphan_blobs_and_their_data_keys", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" }
]
```

## Summary

**Role** engineer. **Depends on** an independent comparison on the current synthetic baseline.

**Origin** Audit §1.3 and vault contract §§6 and 8. Read the [contract](../epic-44.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Start with custody.rs, rotation, recovery and the existing sweep. Inventory fault tests before adding missing cuts around writing keys.next, registration, deletion, rename, directory sync and log commit.
2. Open twice after each cut. Exercise missing or invalid new generations, orphan blobs, withdrawal and erasure. Compare authorised readable ids, findings, anchor and log with the specified recovery state. Include wrong generation refusal.
3. Separate simulated faults from hardware tests. Record assumptions for internal and external storage and pass platform gaps to E45-T02 and E32-T01.

## Acceptance criteria

- [x] RULE-44-02. Every cut recovers idempotently to the contract state or refuses with its specified reason. No acknowledged blob is lost, erased data never reappears and no older key silently takes precedence.

## Verification

```sh
hence query explain ready-recovery-cuts development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl
cargo test --locked -p pneuma-vault --test rotation --test recovery --test writes --test erasure --test restore
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

### Local review

The tests use the audit baseline `dcb1c95` on branch `codex/e44-t02-recovery-cuts`. The authoritative SPL plan concludes `ready-recovery-cuts` in the repository's reference plan walker. The two readiness facts are `task-recovery-cuts` and `no-deps-recovery-cuts`. Hence was unavailable locally.

The five test binaries passed their regular cases on Windows with Rust 1.100.1. Three diagnostic cases were run explicitly and failed as described below. The durability seam refuses calls at precise positions, while the pre-existing fault points stop after named steps. Coverage includes the file store's key registration, old key deletion, the recovery and key renames, their folder syncs, and both sides of the log commit. The two opens preserve the observed log and anchor and check readable records and findings. The low-level vault read checks cover decryptability. Withdrawal and restore checks compare the canonical logged acts and their order.

| Case | Reproduction and observation | Follow-up |
|---|---|---|
| Acknowledged capture | Stop rotation at `RecoveryWritten` with generation 1 held. Open normally, write and receive a capture receipt, then use the secret with an empty key store. Recovery takes the staged generation 2. The log still contains the capture and its blob is `Missing`. | Decide how to invalidate a staged pair before a same-generation rewrite can make it stale. Include a cut on each side of that invalidation and verify the returned receipt and both reopens. |
| Incomplete erasure | Stop the same rotation before registration. Open normally, erase an existing record and stop after `DataKeyDeleted`. The ordinary open sees `Missing`. Recovery from the secret can serve the blob as `Live` from the staged file, which still has its key. | Apply the same recovery decision to erasure. Check that a stopped erasure can be retried and that its data key stays absent on both recovery opens. |
| Interrupted sweep | Stop a single-blob batch at `KeysWritten`. On startup, refuse the `blobs/` sync after the orphan directory is removed. Later opens have no orphan folder and still hold its data key. | Keep the orphan identifiable until the key update is durable. Test interrupted cleanup and preserve keys for held blobs and the refusal to sweep a damaged log. |

The existing opening code also retires the previous held KEK before authenticating the registered next file. The refusal test checks the refusal itself and preservation of log lines and blob files. Recovery ordering for damaged next files belongs with the review of the key custody decision.

### Cases for the `rust` report

The existing workspace test steps include these cases in `test-report-rust`.

- `pneuma-vault::rotation::a_crash_at_each_rotation_step_leaves_a_vault_that_opens`
- `pneuma-vault::rotation::a_cut_at_each_rotation_sync_reopens_at_the_expected_generation_twice`
- `pneuma-vault::rotation::a_held_new_generation_that_cannot_open_refuses_twice`
- `pneuma-vault::recovery::a_restore_at_each_step_of_a_change_opens_the_vault`
- `pneuma-vault::writes::a_fault_at_each_step_of_a_batch_leaves_a_vault_that_opens_and_verifies`
- `pneuma-vault::writes::a_cut_at_each_capture_sync_preserves_acknowledged_blobs_on_two_opens`
- `pneuma-vault::writes::the_start_up_sweep_removes_orphan_blobs_and_their_data_keys`
- `pneuma-vault::erasure::a_crash_at_each_erasure_step_leaves_a_vault_that_verifies_in_memory`
- `pneuma-vault::erasure::a_crash_at_each_erasure_step_leaves_a_vault_that_verifies_on_disk`
- `pneuma-vault::restore::a_reapplication_stopped_at_each_step_finishes_when_opened_again_with_the_anchor_file`
- `pneuma-vault::restore::a_restore_writes_again_each_withdrawal_and_restore_the_anchor_file_lists`

The three diagnostic tests are ignored in the ordinary suite. Enable them when the recovery and sweep remedies land. Acceptance requires all three to pass in the `rust` report at the revision reviewed.

- `pneuma-vault::recovery::recovery_after_an_unregistered_rotation_keeps_a_later_acknowledged_capture`
- `pneuma-vault::recovery::recovery_after_an_unregistered_rotation_keeps_an_erasure_data_key_deleted`
- `pneuma-vault::writes::a_sweep_cut_after_removing_the_orphan_folder_also_drops_its_key`

### Platform evidence

The stops and sync refusals leave the process-visible state on the local filesystem and use orderly writer closure. [E45-T02](../../epic-45-rigour-review/tickets/E45-T02-platform-review.md) needs actual interruptions and storage-specific measurements for the Mac, including internal storage and an external enclosure. [E32-T01](../../epic-32-windows-linux-and-mirror/tickets/E32-T01-windows-and-linux-builds.md) needs Windows flush, rename and WAL ordering evidence. On Windows the canary scans the closed vault so it can read the writer lease. Power-loss and platform measurements, mutations, release tests and GitHub runs remain pending.

### Local remedy

The original findings above describe `636b0de`. Before rewriting the active key file, the vault retires unregistered staging by removing the recovery copy and syncing the vault folder, then removing the staged key file and syncing again. The staged key file keeps the first sync retryable. For a registered change, startup authenticates the newest key file before deleting a previous held KEK or renaming the staged files. Two refusals for missing files, wrong generation, bad format, truncated layout and failed authentication preserve both held generations and the existing files.

The sweep keeps orphan folders until it has synced the key-file update. If a prior attempt renamed the key file and stopped before its directory sync, the retry syncs the vault folder even though the key is already absent from the visible file. Shared blob ids and held records retain their keys. The old order could leave a key behind after losing its only folder association. The current file layout gives no association for repairing that historical state.

The original three diagnostics run in the ordinary suite. The new cases cut both staging retirements, both sides of the active key-file rename and the sweep around key update and directory removal. The capture case checks receipt identity after two recovery opens. The erasure case checks both opens after `DataKeyDeleted` and finishes the erasure after recovery. Add these names to the earlier `rust` report list.

- `pneuma-vault::recovery::a_staging_retirement_cut_before_a_capture_keeps_acknowledged_blobs_recoverable`
- `pneuma-vault::recovery::a_staging_retirement_cut_before_erasure_keeps_the_deleted_key_out_of_restore`
- `pneuma-vault::reads::the_sweep_removes_nothing_while_the_open_time_check_finds_damage`

The additional Windows custody run reported `UnderBackup` in `no_key_under_a_backup_path` where its path-resolution fixture expects an I/O refusal for a path through a regular file. The failure occurs in the existing `FileKeyStore::open` path check before any key is written. Physical power loss, platform flush guarantees and named GitHub evidence remain pending. The `OldDeleted` cut observes the KEK unlink. The following explicit syncs target the vault folder. Durability of the unlink in the key store directory remains part of platform qualification.

### Historical dispute at `636b0de`

At `636b0dea7b79a76ab3691811a5c350fe831f596f` secret-based restore can select stale staged keys after a cut and a current-generation rewrite, and a sweep cut can strand an orphan data key. The Windows diagnostic runs in the local review reproduced those failures at the old revision. The CI report below covers the corresponding regressions at the repair revision.

### CI evidence at `7e888e4`

GitHub push run 50742556474 passed at `7e888e4430c90fce892df5174005c8c3eb96ad6b`. The `rust` job reported both debug and release passes for all 22 cited cases. The archive matched GitHub's SHA-256 `f000502e8fbd0ddc4018a82c967e36b4f26c6c55f768dd6ded0c6f3741e4d799`. The extracted `test-report.json` matched `655b1deef01714b2096ee772f9a86e7205191277cc93ad6ba3121c497a27278c`. [CI run](https://github.com/Berigny/pneuma/actions/runs/50742556474)

The rotation and custody cases cover the staged files, registration, old-key deletion, the renames and directory syncs, and repeated refusal on missing, wrong-generation or damaged files. The capture and sweep cases cover both sides of log commit, receipt and blob survival, orphan cleanup across repeat cuts, and the damaged-log guard. The erasure and recovery cases cover both opens after each cut, restore through the recovery secret, data-key deletion before rotation, and anchored erasure and withdrawal replay. These cases establish the process-level cut coverage in vault contract §17.7.

Hence 0.7.0 on WSL validated Epic 44 and recorded `completed-recovery-cuts` as `agent:engineer` after the online walk established the pinned claim. An initial raw comparison flagged Windows CRLF line endings. The final verification used the exact pinned LF bytes for all 13 artifact files.

### Windows baseline comparison

The Windows rerun of `pneuma-vault::custody::no_key_under_a_backup_path` at `7e888e4` on Rust 1.100.1 returns `UnderBackup` for a path through a regular file, where the fixture expects an I/O refusal. The store source has Git blob `81cb843da1a1a895cb79d21bbce4f2d2ccc2c7b3` and the fixture has blob `d70dbf14d55810ddc5b15b32b6330545e270f48f` at `4357604`, `636b0de` and `7e888e4`. A native synthetic probe observed `NotFound` (Windows error 3) for `file/kek` and successful canonicalization of `file`. The backup-path guard then refused before creating a directory or key. The same custody case passed in the Linux `rust` report.

### Physical power-loss qualification

The captured runs use injected faults and controlled closure. Persistence of directory operations during physical power loss, including the previous KEK's removal from the key store directory, remains with E45-T02 and E32-T01.

### Pull request mutation checks

PR #45's mutation shard 7 reported a survivor in `retire_staged`. The tests allow a mutation that ignores removal errors other than `NotFound`. The sweep and staging cuts in the cited report inject sync failures. A synthetic case can occupy `keys.recovery.next` with a directory while `keys.next` is unregistered and check that the rewrite refuses before changing the active key file. [Mutation shard 7](https://github.com/Berigny/pneuma/actions/runs/50745325124/job/156589697735)

The hand list stopped during validation. Its rotation entry 245 matches the former indentation of the recovery-copy promotion guard in `custody.rs`. [Hand list job](https://github.com/Berigny/pneuma/actions/runs/50745325124/job/156589697480)

### Local follow-up to the mutation failures

`pneuma-vault::recovery::a_capture_refuses_when_the_staged_recovery_copy_cannot_be_removed` replaces the unregistered staged copy with a directory. It checks the platform's removal error, both key files, the log and the earlier acknowledged capture. On Windows the fixture returns `PermissionDenied`. The guard mutation reported success for the same capture and failed the refusal assertion.

Entry 245 now matches the current promotion guard. Its named case, `pneuma-vault::rotation::a_cut_at_each_rotation_sync_reopens_at_the_expected_generation_twice`, failed at the recovery-copy generation assertion with the hand mutation applied. The installed copy stayed at generation 1 while reopening required generation 2. Local mutation checks restored the original source bytes. The pin remains at `7e888e4`. The two named cases and mutation checks on the follow-up revision still need CI evidence.

### Captured recovery follow-up

The Rust report at `c18205f` records all 23 named recovery cases, including the refusal when the staged recovery copy cannot be removed and the two-open rotation checks. All eight mutation shards passed. The hand list caught the missing recovery-copy promotion. [CI run 50760945827](https://github.com/Berigny/pneuma/actions/runs/50760945827) · [Mutation run 50760954897](https://github.com/Berigny/pneuma/actions/runs/50760954897)

### Recheck with snapshot load

The snapshot branch adds cases to the shared erasure and read tests. At `d13246f`, all 23 named recovery cases passed in the Rust report, including the blocked recovery-copy removal and the two-open rotation checks. [CI run 50761977960](https://github.com/Berigny/pneuma/actions/runs/50761977960)
