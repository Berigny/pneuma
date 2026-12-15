# E08-T04 · F5.3 Checkpoint, anchor file and offline export

## Summary

**Role** engineer. **Target** `checkpoint`, the `pneuma-anchor/0` file, `check_anchor_file` and the export's additions in `pneuma-vault`, and `anchor-mismatch` in `pneuma-verify`. **Depends on** [E07-T99](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md).

## Tasks

1. Checkpoint through a `&dyn Signer`.
2. Write the `pneuma-anchor/0` file (`log_id`, `store_key`, the checkpoint object, the signature line, `size`, `head`, `root`), with a `FaultPoint` at each step of its write.
3. Build `check_anchor_file`: a consistency proof after growth (CER `prove.rs:317`), and a root compare at equal size.
4. Add codes by name as decimal strings and the rule-set records to the export, and the finding `anchor-mismatch`.
5. Write `spikes/vectors/vault/anchor-file.json` with SeedSigner, MemLog and ScriptClock, and test identical-bytes retries.

## Acceptance criteria

- [x] RULE-08-05. The anchor file is checked after growth and at equal size, and a mismatched `log_id`, signature or root gives `anchor-mismatch`.
- [x] RULE-08-05. Exports verify offline in a fresh process (MVP (c)).
- [x] RULE-08-01. Zero unexplained mutants, CI is green, and the vault generator's `--check` passes.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_vault_vectors.py --check
cargo test --locked -p pneuma-vault
cargo test --locked -p pneuma-verify
cargo mutants -p pneuma-vault
```

## Notes

Step F5.3 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-vault`](../../../../docs/foundation.md#pneuma-vault-f4-erasure-f5), "Checkpoint", "Anchor file" and "Export", and [5.8](../../../../docs/foundation.md#58-pneuma-vault), "Anchor file".

F5.3 needs only F4.2b ([E07-T03](../../epic-07-vault-and-spine/tickets/E07-T03-vault-reads.md)), so the work list lets it start before F4.7. Handoffs are whole-epic, so the plan waits for E07-T99, which closed on 2026-12-14 ([its Result](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md#result)).

Only the anchor file the person keeps detects a rebuilt store (design 5, ["Checks and limits"](../../../../docs/design.md#checks-and-limits)).

## Result

Done on 2026-12-15.

Built `Vault::checkpoint`, which writes CER's checkpoint through a `&dyn Signer` holding the store key as a batch of its own, past the last batch's time and synced before it returns, and the anchor file `pneuma-anchor/0` in the new `crates/pneuma-vault/src/anchor_file.rs`: `AnchorFile::of` takes the log's newest checkpoint and its witness line, `to_bytes` and `parse` give canonical JSON of eight string members, `signed_by` checks the file offline, and `Vault::write_anchor_file` writes it to a path its caller names, through the durable seam, stopped by `FaultPoint::anchor_file` after each `AnchorStep`, with a retry that succeeds only on identical bytes (`exists` otherwise). `check_anchor_file` compares the log id, checks the signature under the log's store key and signer, then compares the root through CER's inclusion proof at equal size and checks CER's consistency proof against the file's root after growth, against the log's newest checkpoint; a log behind the file is `size`. `Vault::export` now succeeds on a retry over an export with identical bytes, writing a `pneuma.json` a cut export left out, and gives `store: S_EXISTS` otherwise; the codes by name and the rule-set records were already in `pneuma.json` since F4.2b. `pneuma-verify` gives `Finding::AnchorMismatch` through `verify_vault_anchored` and its seam, outside `Finding::ALL` until F10.3, as E16-T03 says. `spikes/vectors/vault/anchor-file.json` holds A1 to A24 from a Python model of CER's `MemLog` (`tools/ref/cerlog.py`) with a pure Python Ed25519 (`tools/ref/ed25519.py`), and `tests/vectors.rs` plays each script on CER's own `MemLog` with `SeedSigner` and `ScriptClock` and matches the bytes. The readings are the vault contract's 37 to 45, reading 45 for the names the leak scan asks for (`check_anchor_file`, `anchor-file.json`), and the verify contract's 18, and in `docs/decisions.md` (2026-12-14, "Readings of the checkpoint, anchor file and export"); a new error code is `no-checkpoint`. `pneuma-verify`'s `verify_export` and the spine's check 10 are unchanged and pass.

**Closed on 2026-12-15.** Merged in `6faa862` from [pull request #20](https://github.com/Berigny/pneuma/pull/20), after main was merged into it in `12e581b` and `86c2176`, and after its vault contract text moved to section 14 and readings 37 to 45 in `2294179`, since rotation had taken section 13 and readings 32 to 36. CI run 49497136649 at `6faa862` passed 10 of 10 jobs, and the pull request's mutants run 49491837847 passed. The record is pinned at that commit. The two RULE-08-05 claims cite the anchor-file, vector, verifier and export tests from the `rust` job's report, with the report's sha256 pinned, and the first also the `vectors` job; RULE-08-01 cites the `rust`, `vectors` and `scan` jobs whole.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:checkpoint-and-export"
context = "epic-08"
goal = "Write checkpoints and the anchor file the person keeps, check it against the log after growth and at equal size, retry anchor files and exports only on identical bytes, and verify exports offline."
commit = "6faa8621112257bd51b12ef24d65279370a8b214"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-08-05-anchor"
says = "The anchor file is checked after growth and at equal size, and a mismatched log_id, signature or root gives anchor-mismatch."
artifacts = [{ path = "docs/contracts/vault.md", section = "14.3 The check", sha256 = "6675fe14b517b4f83349d6e110c68a6a08a27d5dbb2d79bfd0c58bc802ddf8bc" }, { path = "crates/pneuma-vault/src/anchor_file.rs", sha256 = "d73e778a11182cc79eada0d71a78ee7ddd88be156f96d1ba242ca4396c5552c5" }, { path = "crates/pneuma-vault/tests/anchor_file.rs", sha256 = "5b926943f56dd9e98213f9a350c59e2ca9db9c79b7f05ee48bcb24a31b168418" }, { path = "spikes/vectors/vault/anchor-file.json", sha256 = "e7272d8f70f62551d33c36f682094f553e7264ffd6f6e61efcf0b355be91c980" }, { path = "crates/pneuma-verify/src/check.rs", sha256 = "285ed76199992d7fd15b9525083d4ad8b15f8d1fc7f2025374e670162db02706" }, { path = "crates/pneuma-verify/tests/vault.rs", sha256 = "3e2b18a019c92203907cd55f57395b12e400eb0b4f3325cf57a2c703e6a410a2" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test anchor_file --test vectors", by = "local" }, { command = "cargo test --locked -p pneuma-verify --test vault anchor", by = "local" }, { command = "python3 -B tools/make_vault_vectors.py --check", by = "local" }]
captured = [{ run = "49497136649", job = "rust", test = "pneuma-vault::anchor_file::the_anchor_file_is_checked_after_growth_and_at_equal_size", report = "1a40f18ce8179b80fa1f199db6516c9b41143d32047db3f3f88924e296f850c8" }, { run = "49497136649", job = "rust", test = "pneuma-vault::anchor_file::a_mismatched_log_id_signature_root_or_size_gives_its_mismatch", report = "1a40f18ce8179b80fa1f199db6516c9b41143d32047db3f3f88924e296f850c8" }, { run = "49497136649", job = "rust", test = "pneuma-vault::anchor_file::an_edited_entry_the_anchor_file_covers_gives_a_root_mismatch", report = "1a40f18ce8179b80fa1f199db6516c9b41143d32047db3f3f88924e296f850c8" }, { run = "49497136649", job = "rust", test = "pneuma-vault::vectors::anchor_file_checks_give_each_vector_s_verdict", report = "1a40f18ce8179b80fa1f199db6516c9b41143d32047db3f3f88924e296f850c8" }, { run = "49497136649", job = "rust", test = "pneuma-verify::vault::an_anchor_file_that_does_not_match_the_log_is_a_mismatch_finding", report = "1a40f18ce8179b80fa1f199db6516c9b41143d32047db3f3f88924e296f850c8" }, { run = "49497136649", job = "vectors" }]

[[claim]]
id = "rule-08-05-export-offline"
says = "Exports verify offline in a fresh process (MVP (c)), and a retry of an export or an anchor file succeeds only on identical bytes."
artifacts = [{ path = "docs/contracts/vault.md", section = "14.5 Export retries", sha256 = "f8527bc26a301ef72023508dc871438cf32a8121b8e5838fa96d4b4403d3d6c7" }, { path = "crates/pneuma-vault/src/reads.rs", sha256 = "e4b8ffda2054c44dc9d3a6594ce27ae9cc95430125f564341227fce13ce1c3d1" }, { path = "crates/pneuma-verify/tests/export.rs", sha256 = "6f8a49913628d147a911b39787f5e104c32dc7cb12ada6a5e52e02b379620f94" }]
checks = [{ command = "cargo test --locked -p pneuma-verify --test export", by = "local" }, { command = "cargo test --locked -p pneuma-vault --test anchor_file retries", by = "local" }]
captured = [{ run = "49497136649", job = "rust", test = "pneuma-verify::export::an_export_after_a_checkpoint_verifies_offline_and_its_retry_changes_nothing", report = "1a40f18ce8179b80fa1f199db6516c9b41143d32047db3f3f88924e296f850c8" }, { run = "49497136649", job = "rust", test = "pneuma-verify::export::a_clean_export_passes_in_a_fresh_process_and_recomputes_a_b_and_c", report = "1a40f18ce8179b80fa1f199db6516c9b41143d32047db3f3f88924e296f850c8" }, { run = "49497136649", job = "rust", test = "pneuma-vault::anchor_file::retries_of_anchor_files_and_exports_succeed_only_on_identical_bytes", report = "1a40f18ce8179b80fa1f199db6516c9b41143d32047db3f3f88924e296f850c8" }]

[[claim]]
id = "rule-08-01"
says = "Zero unexplained mutants, CI is green, and the vault generator's --check passes."
artifacts = [{ path = "tools/make_vault_vectors.py", sha256 = "1844d158b46dbfa006ba5e33585c0e7d3eb6724eaa67459073ad581a7d0ec350" }, { path = "docs/contracts/vault.md", section = "cargo-mutants", sha256 = "c1722035ccb22b6cfde600dfc547003dcd638760f3806402edbb20949ca68b44" }]
checks = [{ command = "python3 -B tools/make_vault_vectors.py --check", by = "local" }, { command = "cargo mutants --in-diff", by = "local" }]
captured = [{ run = "49497136649", job = "rust" }, { run = "49497136649", job = "vectors" }, { run = "49497136649", job = "scan" }]
```
