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

- [ ] RULE-08-05. The anchor file is checked after growth and at equal size, and a mismatched `log_id`, signature or root gives `anchor-mismatch`.
- [ ] RULE-08-05. Exports verify offline in a fresh process (MVP (c)).
- [ ] RULE-08-01. Zero unexplained mutants, CI is green, and the vault generator's `--check` passes.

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

In progress, on 2026-12-14.

Built `Vault::checkpoint`, which writes CER's checkpoint through a `&dyn Signer` holding the store key as a batch of its own, past the last batch's time and synced before it returns, and the anchor file `pneuma-anchor/0` in the new `crates/pneuma-vault/src/anchor_file.rs`: `AnchorFile::of` takes the log's newest checkpoint and its witness line, `to_bytes` and `parse` give canonical JSON of eight string members, `signed_by` checks the file offline, and `Vault::write_anchor_file` writes it to a path its caller names, through the durable seam, stopped by `FaultPoint::anchor_file` after each `AnchorStep`, with a retry that succeeds only on identical bytes (`exists` otherwise). `check_anchor_file` compares the log id, checks the signature under the log's store key and signer, then compares the root through CER's inclusion proof at equal size and checks CER's consistency proof against the file's root after growth, against the log's newest checkpoint; a log behind the file is `size`. `Vault::export` now succeeds on a retry over an export with identical bytes, writing a `pneuma.json` a cut export left out, and gives `store: S_EXISTS` otherwise; the codes by name and the rule-set records were already in `pneuma.json` since F4.2b. `pneuma-verify` gives `Finding::AnchorMismatch` through `verify_vault_anchored` and its seam, outside `Finding::ALL` until F10.3, as E16-T03 says. `spikes/vectors/vault/anchor-file.json` holds A1 to A24 from a Python model of CER's `MemLog` (`tools/ref/cerlog.py`) with a pure Python Ed25519 (`tools/ref/ed25519.py`), and `tests/vectors.rs` plays each script on CER's own `MemLog` with `SeedSigner` and `ScriptClock` and matches the bytes. The readings are the vault contract's 37 to 45, reading 45 for the names the leak scan asks for (`check_anchor_file`, `anchor-file.json`), and the verify contract's 18, and in `docs/decisions.md` (2026-12-14, "Readings of the checkpoint, anchor file and export"); a new error code is `no-checkpoint`. `pneuma-verify`'s `verify_export` and the spine's check 10 are unchanged and pass.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:checkpoint-and-export"
context = "epic-08"
goal = "Write checkpoints and the anchor file the person keeps, check it against the log after growth and at equal size, retry anchor files and exports only on identical bytes, and verify exports offline."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-08-05-anchor"
says = "The anchor file is checked after growth and at equal size, and a mismatched log_id, signature or root gives anchor-mismatch."
artifacts = [{ path = "docs/contracts/vault.md", section = "14.3 The check" }, { path = "crates/pneuma-vault/src/anchor_file.rs" }, { path = "crates/pneuma-vault/tests/anchor_file.rs" }, { path = "spikes/vectors/vault/anchor-file.json" }, { path = "crates/pneuma-verify/src/check.rs" }, { path = "crates/pneuma-verify/tests/vault.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test anchor_file --test vectors", by = "local" }, { command = "cargo test --locked -p pneuma-verify --test vault anchor", by = "local" }, { command = "python3 -B tools/make_vault_vectors.py --check", by = "local" }]
captured = []

[[claim]]
id = "rule-08-05-export-offline"
says = "Exports verify offline in a fresh process (MVP (c)), and a retry of an export or an anchor file succeeds only on identical bytes."
artifacts = [{ path = "docs/contracts/vault.md", section = "14.5 Export retries" }, { path = "crates/pneuma-vault/src/reads.rs" }, { path = "crates/pneuma-verify/tests/export.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-verify --test export", by = "local" }, { command = "cargo test --locked -p pneuma-vault --test anchor_file retries", by = "local" }]
captured = []

[[claim]]
id = "rule-08-01"
says = "Zero unexplained mutants, CI is green, and the vault generator's --check passes."
artifacts = [{ path = "tools/make_vault_vectors.py" }, { path = "docs/contracts/vault.md", section = "cargo-mutants" }]
checks = [{ command = "python3 -B tools/make_vault_vectors.py --check", by = "local" }, { command = "cargo mutants --in-diff", by = "local" }]
captured = []
```
