# E44-T02 · Prove recovery across each write boundary

## Record

```record
trace = "ticket-walk/0"
subject = "task:recovery-cuts"
context = "epic-44"
goal = "Audit §1.3 and vault contract §§6 and 8. Prove recovery across each write boundary."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-44-02"
says = "Every cut recovers idempotently to the contract state or refuses with its specified reason. No acknowledged blob is lost, erased data never reappears and no older key silently takes precedence."
artifacts = [
  { path = "crates/pneuma-vault/tests/common/mod.rs" },
  { path = "crates/pneuma-vault/tests/rotation.rs" },
  { path = "crates/pneuma-vault/tests/recovery.rs" },
  { path = "crates/pneuma-vault/tests/writes.rs" },
  { path = "crates/pneuma-vault/tests/erasure.rs" },
  { path = "crates/pneuma-vault/tests/restore.rs" },
  { path = "docs/contracts/vault.md", section = "17.7 Interruption checks for E44-T02" }
]
checks = [
  { command = "python3 -I development/tools/plan_walk.py --no-hence --offline --strict --emit target/plan-sets development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl", by = "local" },
  { command = "cargo test --locked -p pneuma-vault --test rotation --test recovery --test writes --test erasure --test restore", by = "local" },
  { command = "cargo test --locked -p pneuma-vault --test recovery recovery_after_an_unregistered_rotation -- --ignored", by = "local" },
  { command = "cargo test --locked -p pneuma-vault --test writes a_sweep_cut_after_removing_the_orphan_folder_also_drops_its_key -- --ignored", by = "local" },
  { command = "cargo clippy --locked -p pneuma-vault --tests -- -D warnings", by = "local" },
  { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }
]
disputed = "Secret-based restore can select stale staged keys after a cut and a current-generation rewrite. A sweep cut can strand an orphan data key."
```

## Summary

**Role** engineer. **Depends on** an independent comparison on the current synthetic baseline.

**Origin** Audit §1.3 and vault contract §§6 and 8. Read the [contract](../epic-44.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Start with custody.rs, rotation, recovery and the existing sweep. Inventory fault tests before adding missing cuts around writing keys.next, registration, deletion, rename, directory sync and log commit.
2. Open twice after each cut. Exercise missing or invalid new generations, orphan blobs, withdrawal and erasure. Compare authorised readable ids, findings, anchor and log with the specified recovery state. Include wrong generation refusal.
3. Separate simulated faults from hardware tests. Record assumptions for internal and external storage and pass platform gaps to E45-T02 and E32-T01.

## Acceptance criteria

- [ ] RULE-44-02. Every cut recovers idempotently to the contract state or refuses with its specified reason. No acknowledged blob is lost, erased data never reappears and no older key silently takes precedence.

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
