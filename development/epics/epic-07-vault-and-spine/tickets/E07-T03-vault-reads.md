# E07-T03 · F4.2b pneuma-vault reads: idempotency map, fact log, blob state, hit verification and export

## Summary

**Role** engineer. **Target** `pneuma-vault`'s idempotency map, `Written`, `facts()`, `open_blob` with `BlobState`, `verify_hit` and `export`. **Depends on** [E07-T02](E07-T02-vault-writes.md).

## Tasks

1. Build the idempotency map. It is looked up inside the lease before a blob is sealed, and a hit returns the original receipts read back from the log and writes nothing. Keep it in memory, sealed beside the index snapshot, and rebuild it past its header's seq from the keys inside each live record's blob.
2. Return `Written::New` or `Written::Already`, and keep each live record's keyed witness hash in the map.
3. Expose `facts()` as a `FactLog`, and `open_blob` with `BlobState`.
4. Build `verify_hit`: one `prove::inclusion` at open against the newest checkpoint (CER `prove.rs:157`), with leaf hashes kept in memory; then, per hit, the object re-hashed and the blob checked. Entries after the checkpoint are checked along the chain.
5. Export through CER's `export`, plus codes and rule sets.

## Acceptance criteria

- [ ] RULE-07-04. A second delivery of a turn, and of its prompt, returns the original receipts, creates no blob file and leaves the log head unchanged. Two stops with different bytes give two records.
- [ ] RULE-07-04. Both crash cases pass: a crash between the blob's sync and `commit`, and one after `commit` with the map's file lost.
- [ ] RULE-07-06. An edited object row in a copy of `log.db` fails only its own hit, and an edited entry fails the open-time check.
- [ ] RULE-07-04 and RULE-07-06. Every test passes on MemLog and SqliteLog.
- [ ] RULE-07-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-vault
cargo mutants -p pneuma-vault
```

## Notes

Step F4.2b in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3](../../../../docs/foundation.md#pneuma-vault-f4-erasure-f5), "Idempotency", "Reads", "Hit verification" and "Export", and [5.8](../../../../docs/foundation.md#58-pneuma-vault), "Idempotency" and "Hit verification".

CLAIM-07-02 rests on this ticket and on [E07-T02](E07-T02-vault-writes.md) ([finding 03](../findings/03-single-writer.md)).

A re-delivery after erasure (question 26) is F5.1b's, in [E08-T02](../../epic-08-erasure-and-recovery/tickets/E08-T02-erasure-steps.md).

## Result

In progress, on 2026-12-13. Built part 2's second half of `docs/contracts/vault.md` (sections 9 to 12) and, in `crates/pneuma-vault`, the idempotency map (`idem.rs`), kept in memory, sealed by `Vault::seal_map` as `idem` in the snapshot format `pneuma-snapshot/0`, and rebuilt at start-up past its seq from each live record's blob; `Vault::lookup`; `Written::New` and `Written::Already`, whose receipts are read back from the log; `partly-held` for a batch some of whose blobs are held; each live record's keyed witness hash (`witness_of`); `facts()`, a `MemFactLog` read on after each batch; `open_blob` with `BlobState`; the open-time check (`hits.rs`), one `prove::inclusion` against the newest checkpoint and the tail checked along the chain, with `verify_hit` re-reading the object and opening the blob per hit; and `export`, CER's export with `pneuma.json` beside it holding each record's codes by name and the rule-set records. Three error codes are added: `partly-held`, `unknown-record` and `bad-code`. A retry of a committed capture is now `Written::Already` and syncs nothing. The contract records eleven readings (20 to 30), among them a departure: the open-time check keeps a verdict per entry, not every entry's leaf hash; `docs/decisions.md` lists them. The tests in `tests/reads.rs` run on both logs, editing the log's text through a wrapper, and two edit a closed copy of a SQLite `log.db`. A local `cargo mutants -p pneuma-vault` tested 470 mutants: 368 caught, 102 unviable, none missed and no timeouts, with one exclusion, `IdemMap::holds` returning `false`, which is equivalent; the first run's four misses and four timeouts are explained in the contract's "cargo-mutants" section. All five hand mutants of the vault are killed. Not yet closed: no CI run has passed on it.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:vault-reads"
context = "epic-07"
goal = "Return the original receipts for a delivery the vault holds, through a map rebuilt from the blobs after any crash, and read the log back as facts, blob states, checked hits and an export."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-07-04-redelivery"
says = "A second delivery of a turn, and of its prompt, returns the original receipts, creates no blob file and leaves the log head unchanged. Two stops with different bytes give two records."
artifacts = [{ path = "docs/contracts/vault.md", section = "9. The idempotency map" }, { path = "crates/pneuma-vault/src/idem.rs" }, { path = "crates/pneuma-vault/src/vault.rs" }, { path = "crates/pneuma-vault/src/reads.rs" }, { path = "crates/pneuma-vault/tests/reads.rs" }, { path = "crates/pneuma-vault/tests/common/reads.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test reads a_second_delivery", by = "local" }]
captured = []

[[claim]]
id = "rule-07-04-crashes"
says = "Both crash cases pass: a crash between the blob's sync and commit, and one after commit with the map's file lost."
artifacts = [{ path = "docs/contracts/vault.md", section = "9.4 The crash cases" }, { path = "crates/pneuma-vault/src/idem.rs" }, { path = "crates/pneuma-vault/src/reads.rs" }, { path = "crates/pneuma-vault/tests/reads.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test reads a_crash", by = "local" }, { command = "cargo test --locked -p pneuma-vault --test reads a_map_file", by = "local" }]
captured = []

[[claim]]
id = "rule-07-06-hits"
says = "An edited object row in a copy of log.db fails only its own hit, and an edited entry fails the open-time check."
artifacts = [{ path = "docs/contracts/vault.md", section = "11. Hit verification" }, { path = "crates/pneuma-vault/src/hits.rs" }, { path = "crates/pneuma-vault/src/reads.rs" }, { path = "crates/pneuma-vault/tests/reads.rs" }, { path = "crates/pneuma-vault/tests/common/reads.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test reads edited", by = "local" }, { command = "cargo test --locked -p pneuma-vault --test reads with_no_checkpoint", by = "local" }]
captured = []

[[claim]]
id = "rule-07-04-06-both-logs"
says = "Every test passes on MemLog and SqliteLog."
artifacts = [{ path = "docs/contracts/vault.md", section = "10. The fact log and blobs" }, { path = "docs/contracts/vault.md", section = "12. Export" }, { path = "crates/pneuma-vault/src/reads.rs" }, { path = "crates/pneuma-vault/tests/reads.rs" }, { path = "crates/pneuma-vault/tests/writes.rs" }, { path = "crates/pneuma-vault/tests/clock.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault", by = "local" }]
captured = []

[[claim]]
id = "rule-07-01-close"
says = "Zero unexplained mutants, and CI is green."
artifacts = [{ path = "docs/contracts/vault.md", section = "Mutants" }, { path = "docs/contracts/vault.md", section = "Readings" }, { path = "docs/decisions.md", section = "2026-12-13" }, { path = ".cargo/mutants.toml" }, { path = "tools/hand_mutants.toml" }]
checks = [{ command = "cargo mutants -p pneuma-vault", by = "local" }, { command = "python3 -B tools/hand_mutants.py vault:", by = "local" }]
captured = []
```
