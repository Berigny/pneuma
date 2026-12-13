# E07-T02 · F4.2a pneuma-vault writes: init, rule-set records, batches and durable commits

## Summary

**Role** engineer. **Target** `pneuma-vault`'s init and open, rule-set records, `write_capture`, `append_events`, `sync_durable` on the log and the `FaultPoint` seam. **Depends on** [E07-T01](E07-T01-vault-core.md) and [E06-T99](../../epic-06-decide-and-state/tickets/E06-T99-finalise.md).

## Tasks

1. Build `init` and open over CER. `store/` holds CER files only, and `init` needs it empty.
2. Write each shipped rule set as a rule-set record at `init`, and again at the next open only when its hash changes.
3. Write a capture as one `commit`, and events with `append_if_heads`, where a duplicate of a deterministic event is success.
4. Call `sync_durable` on `store/log.db-wal`, opened read-only, after each `commit` and before any receipt.
5. Add the `FaultPoint` seam, the orphan sweep at start-up and identical-bytes retries.
6. Record question 25's default in `docs/decisions.md`.
7. Open each write batch at a `received_at` past the last batch's, waiting for the clock or refusing to write ([state crate contract](../../../../docs/contracts/state.md), reading 1; [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner), question 28, whose default the plan takes). The question's alternative, a batch marker in the profile fixed at gate D, would remove this task and its criterion; the owner may still choose it before the profile freezes.

## Acceptance criteria

- [ ] RULE-07-03. Batch, duplicate, stale-heads, rule-set-record and fault-point tests pass on MemLog and SqliteLog.
- [ ] RULE-07-03. The counting seam shows sync_durable before every receipt.
- [ ] RULE-07-03. Retries succeed only on identical bytes.
- [ ] RULE-07-09. Under a clock that repeats, steps back or moves less than a millisecond, no two batches share a `received_at`.
- [ ] RULE-07-01. Zero unexplained mutants, CI is green, and question 25's default is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-vault
cargo run --locked -p pneuma-scan -- deletes
cargo mutants -p pneuma-vault
```

The `macos` job runs the vault tests on Apple's path, where `sync_durable` is expected to issue `F_FULLFSYNC`. Its cost per batch is measured on a Mac in [E20-T01](../../epic-20-mac-timings-and-idle/tickets/E20-T01-flush-cost.md).

## Notes

Step F4.2a in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3](../../../../docs/foundation.md#pneuma-vault-f4-erasure-f5), "Init and open", "One batch per capture" and "Durable on macOS", and [5.8](../../../../docs/foundation.md#58-pneuma-vault), "Batches", "Rule-set records", "Durability seam" and "Fault points".

F4.2a needs F4.1 and F3.4 ([E06-T01](../../epic-06-decide-and-state/tickets/E06-T01-decide-crate.md)), not all of Epic 06. Handoffs are whole-epic, so the plan waits for E06-T99.

Question 25 is in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner). Its alternative needs a CER change and a new pin, so only the owner can choose it ([finding 02](../findings/02-open-questions.md)).

The orphan sweep removes files. `pneuma-scan deletes` allows that only there, in the erasure module and in tests ([scan.md](../../../../docs/contracts/scan.md#12-the-delete-guard)).

## Result

In progress, on 2026-12-13. Built part 2's first half of `docs/contracts/vault.md` (sections 7 and 8) and, in `crates/pneuma-vault`, `Vault::init`, `open` and `reopen` over CER's `MemLog` and `SqliteLog` (`Ledger`), the rule-set records written at init and again at an open only for a new hash, `write_capture` and `append_events` as one `commit` each, with `if_heads` for kinds that replace their `prev`, the batch clock that opens each batch past the last batch's `received_at` or refuses with `clock-behind`, `sync_durable` on `store/log.db-wal` after each commit and before any receipt, `FaultPoint::batch` at each `BatchStep`, the start-up sweep of orphan blobs and their data keys, and retries that succeed only on identical bytes. CER is a new dependency at its pinned commit, unchanged. The vault takes rule-set records from its caller, so it does not depend on the rule engine. Six error codes are added: `clock-behind`, `blob-differs`, `blob-mismatch`, `record`, `foreign-file` and `store`. The contract records eleven readings (9 to 19), among them that a blob lies in a folder named by its record id, `blobs/<record>/<blob id>`, which departs from the foundation's flat layout; `docs/decisions.md` lists them and takes question 25's default. The tests in `tests/writes.rs` and `tests/clock.rs` run on both logs. A local `cargo mutants -p pneuma-vault` tested 322 mutants: 236 caught, 86 unviable, none missed and no timeouts, with no exclusions; the first run's three misses were test gaps, closed as the contract's "cargo-mutants" section says. Two hand mutants of the batch clock are in `tools/hand_mutants.toml`, and all five of the vault's are killed. Not yet closed: no CI run has passed on it.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:vault-writes"
context = "epic-07"
goal = "Open the vault over a CER log, write rule sets and every batch whole, past the last batch's time and durable before its receipt, and leave a vault that opens after a stop at any step."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-07-03-batches"
says = "Batch, duplicate, stale-heads, rule-set-record and fault-point tests pass on MemLog and SqliteLog."
artifacts = [{ path = "docs/contracts/vault.md", section = "7. Init and open" }, { path = "docs/contracts/vault.md", section = "8. Batches" }, { path = "crates/pneuma-vault/src/vault.rs" }, { path = "crates/pneuma-vault/src/ledger.rs" }, { path = "crates/pneuma-vault/src/sweep.rs" }, { path = "crates/pneuma-vault/tests/writes.rs" }, { path = "crates/pneuma-vault/tests/common/writes.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test writes", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- deletes", by = "local" }]
captured = []

[[claim]]
id = "rule-07-03-durable"
says = "The counting seam shows sync_durable before every receipt."
artifacts = [{ path = "docs/contracts/vault.md", section = "8.4 Durable after commit" }, { path = "crates/pneuma-vault/src/vault.rs" }, { path = "crates/pneuma-vault/tests/writes.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test writes sync_durable", by = "local" }]
captured = []

[[claim]]
id = "rule-07-03-retries"
says = "Retries succeed only on identical bytes."
artifacts = [{ path = "docs/contracts/vault.md", section = "8.6 Fault points and retries" }, { path = "crates/pneuma-vault/src/vault.rs" }, { path = "crates/pneuma-vault/tests/writes.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test writes retries", by = "local" }]
captured = []

[[claim]]
id = "rule-07-09-times"
says = "Under a clock that repeats, steps back or moves less than a millisecond, no two batches share a received_at."
artifacts = [{ path = "docs/contracts/vault.md", section = "8.3 Batch times" }, { path = "crates/pneuma-vault/src/gate.rs" }, { path = "crates/pneuma-vault/tests/clock.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test clock", by = "local" }]
captured = []

[[claim]]
id = "rule-07-01-close"
says = "Zero unexplained mutants, CI is green, and question 25's default is recorded in docs/decisions.md."
artifacts = [{ path = "docs/contracts/vault.md", section = "Mutants" }, { path = "docs/contracts/vault.md", section = "Readings" }, { path = "docs/decisions.md", section = "2026-12-13" }, { path = ".cargo/mutants.toml" }, { path = "tools/hand_mutants.toml" }]
checks = [{ command = "cargo mutants -p pneuma-vault", by = "local" }, { command = "python3 -B tools/hand_mutants.py vault:", by = "local" }]
captured = []
```
