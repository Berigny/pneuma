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

- [x] RULE-07-04. A second delivery of a turn, and of its prompt, returns the original receipts, creates no blob file and leaves the log head unchanged. Two stops with different bytes give two records.
- [x] RULE-07-04. Both crash cases pass: a crash between the blob's sync and `commit`, and one after `commit` with the map's file lost.
- [x] RULE-07-06. An edited object row in a copy of `log.db` fails only its own hit, and an edited entry fails the open-time check.
- [x] RULE-07-04 and RULE-07-06. Every test passes on MemLog and SqliteLog.
- [x] RULE-07-01. Zero unexplained mutants, and CI is green.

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

Done on 2026-12-13. Built part 2's second half of `docs/contracts/vault.md` (sections 9 to 12) and, in `crates/pneuma-vault`, the idempotency map (`idem.rs`), kept in memory, sealed by `Vault::seal_map` as `idem` in the snapshot format `pneuma-snapshot/0`, and rebuilt at start-up past its seq from each live record's blob; `Vault::lookup`; `Written::New` and `Written::Already`, whose receipts are read back from the log; `partly-held` for a batch some of whose blobs are held; each live record's keyed witness hash (`witness_of`); `facts()`, a `MemFactLog` read on after each batch; `open_blob` with `BlobState`; the open-time check (`hits.rs`), one `prove::inclusion` against the newest checkpoint and the tail checked along the chain, with `verify_hit` re-reading the object and opening the blob per hit; and `export`, CER's export with `pneuma.json` beside it holding each record's codes by name and the rule-set records. Three error codes are added: `partly-held`, `unknown-record` and `bad-code`. A retry of a committed capture is now `Written::Already` and syncs nothing. The contract records eleven readings (20 to 30), among them a departure: the open-time check keeps a verdict per entry, not every entry's leaf hash; `docs/decisions.md` lists them. The tests in `tests/reads.rs` run on both logs, editing the log's text through a wrapper, and two edit a closed copy of a SQLite `log.db`. A local `cargo mutants -p pneuma-vault` tested 470 mutants: 368 caught, 102 unviable, none missed and no timeouts, with one exclusion, `IdemMap::holds` returning `false`, which is equivalent; the first run's four misses and four timeouts are explained in the contract's "cargo-mutants" section. All five hand mutants of the vault are killed.

**Closed on 2026-12-14.** Merged in `ed34927` from [pull request #8](https://github.com/Berigny/pneuma/pull/8), after main was merged into its branch; CI run 49130201003 passed 10 of 10 jobs there. The record is pinned at that commit, and each claim cites the tests that show it from the `rust` job's report, with the report's sha256 pinned; `plan_walk.py --strict` found each passed. The close claim cites the jobs that run the vault's tests, `macos` among them. The pull request's `mutants` workflow, run 49128725302 at `228a614`, passed every shard over the changed lines and all hand mutants; the checker admits only `ci.yml` jobs until [E42-T13](../../epic-42-plan-with-own-logic/tickets/E42-T13-mutants-capture.md), so it is named here.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:vault-reads"
context = "epic-07"
goal = "Return the original receipts for a delivery the vault holds, through a map rebuilt from the blobs after any crash, and read the log back as facts, blob states, checked hits and an export."
commit = "ed349278db725f95b5f0ceb2080093d20165b1b2"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-07-04-redelivery"
says = "A second delivery of a turn, and of its prompt, returns the original receipts, creates no blob file and leaves the log head unchanged. Two stops with different bytes give two records."
artifacts = [{ path = "docs/contracts/vault.md", section = "9. The idempotency map", sha256 = "a0ec1c7af0c3f5f8fa1d340e4a55ab7a4aa0624ad2c2fc4cc6d9d2eb2cf6c9fc" }, { path = "crates/pneuma-vault/src/idem.rs", sha256 = "a72544e07bb3e03cfc900a7049c8356deab3b39124286e36ebaeaeabc4124f04" }, { path = "crates/pneuma-vault/src/vault.rs", sha256 = "ec6651c9c6fbf6860108796146a45499e8ea70dbe415b0609d7ec20c4a7e51cc" }, { path = "crates/pneuma-vault/src/reads.rs", sha256 = "fab286b31258633d62e830f08f3a1b9f54ecdafc473cd13667ece4ce05c5bc5a" }, { path = "crates/pneuma-vault/tests/reads.rs", sha256 = "f2cc1ec8d238a040f52d540010b1e0819312cb1323c6ac790b0a9bc88c29cc72" }, { path = "crates/pneuma-vault/tests/common/reads.rs", sha256 = "2cb302313144d25e13315e5de656ca82784d7b5479dbe65fb59197a122a0a9b4" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test reads a_second_delivery", by = "local" }]
captured = [{ run = "49130201003", job = "rust", test = "pneuma-vault::reads::a_second_delivery_returns_the_original_receipts_and_writes_nothing", report = "587030aee8579cf1b8db6564b184a8524c538e79e688204941920b86f96afe79" }]

[[claim]]
id = "rule-07-04-crashes"
says = "Both crash cases pass: a crash between the blob's sync and commit, and one after commit with the map's file lost."
artifacts = [{ path = "docs/contracts/vault.md", section = "9.4 The crash cases", sha256 = "d06ccc7a7a31341b97059bcf40c1453b6294d9406937ea7dec995ae6f5c0c915" }, { path = "crates/pneuma-vault/src/idem.rs", sha256 = "a72544e07bb3e03cfc900a7049c8356deab3b39124286e36ebaeaeabc4124f04" }, { path = "crates/pneuma-vault/src/reads.rs", sha256 = "fab286b31258633d62e830f08f3a1b9f54ecdafc473cd13667ece4ce05c5bc5a" }, { path = "crates/pneuma-vault/tests/reads.rs", sha256 = "f2cc1ec8d238a040f52d540010b1e0819312cb1323c6ac790b0a9bc88c29cc72" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test reads a_crash", by = "local" }, { command = "cargo test --locked -p pneuma-vault --test reads a_map_file", by = "local" }]
captured = [{ run = "49130201003", job = "rust", test = "pneuma-vault::reads::a_crash_between_the_blob_s_sync_and_commit_leaves_one_record", report = "587030aee8579cf1b8db6564b184a8524c538e79e688204941920b86f96afe79" },
            { run = "49130201003", job = "rust", test = "pneuma-vault::reads::a_crash_after_commit_with_the_map_s_file_lost_returns_the_original_receipts", report = "587030aee8579cf1b8db6564b184a8524c538e79e688204941920b86f96afe79" }]

[[claim]]
id = "rule-07-06-hits"
says = "An edited object row in a copy of log.db fails only its own hit, and an edited entry fails the open-time check."
artifacts = [{ path = "docs/contracts/vault.md", section = "11. Hit verification", sha256 = "73b3f3a06a41fb7b45f0c7b53736a43ac5d947f2128ee641abc9814329754c93" }, { path = "crates/pneuma-vault/src/hits.rs", sha256 = "10bf533ba2d8530d54beb6ab90f32efe3c87d1cab4bbecadaf9c60f410116447" }, { path = "crates/pneuma-vault/src/reads.rs", sha256 = "fab286b31258633d62e830f08f3a1b9f54ecdafc473cd13667ece4ce05c5bc5a" }, { path = "crates/pneuma-vault/tests/reads.rs", sha256 = "f2cc1ec8d238a040f52d540010b1e0819312cb1323c6ac790b0a9bc88c29cc72" }, { path = "crates/pneuma-vault/tests/common/reads.rs", sha256 = "2cb302313144d25e13315e5de656ca82784d7b5479dbe65fb59197a122a0a9b4" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test reads edited", by = "local" }, { command = "cargo test --locked -p pneuma-vault --test reads with_no_checkpoint", by = "local" }]
captured = [{ run = "49130201003", job = "rust", test = "pneuma-vault::reads::an_edited_object_row_in_a_copy_of_log_db_fails_only_its_own_hit", report = "587030aee8579cf1b8db6564b184a8524c538e79e688204941920b86f96afe79" },
            { run = "49130201003", job = "rust", test = "pneuma-vault::reads::an_edited_entry_in_a_copy_of_log_db_fails_the_open_time_check", report = "587030aee8579cf1b8db6564b184a8524c538e79e688204941920b86f96afe79" },
            { run = "49130201003", job = "rust", test = "pneuma-vault::reads::an_edited_object_fails_only_its_own_hit_and_an_edited_entry_the_open_time_check", report = "587030aee8579cf1b8db6564b184a8524c538e79e688204941920b86f96afe79" }]

[[claim]]
id = "rule-07-04-06-both-logs"
says = "Every test passes on MemLog and SqliteLog."
artifacts = [{ path = "docs/contracts/vault.md", section = "10. The fact log and blobs", sha256 = "e98b1cc6b7fd33cc50d9a8b423ee89cc00e80c50b11ee54ac8030eb3ccb5450f" }, { path = "docs/contracts/vault.md", section = "12. Export", sha256 = "18dbe1b792e8562631d2d7458f1f60026c5b18bbf63cae9988d13a2b20e04d79" }, { path = "crates/pneuma-vault/src/reads.rs", sha256 = "fab286b31258633d62e830f08f3a1b9f54ecdafc473cd13667ece4ce05c5bc5a" }, { path = "crates/pneuma-vault/tests/reads.rs", sha256 = "f2cc1ec8d238a040f52d540010b1e0819312cb1323c6ac790b0a9bc88c29cc72" }, { path = "crates/pneuma-vault/tests/writes.rs", sha256 = "b8046576161f07b5c7dd1a3bc57593078915aedd994b9740135b9329358064bf" }, { path = "crates/pneuma-vault/tests/clock.rs", sha256 = "d374e2d2e1b1be43676364a165d4f6d49087a41e0f89e6982625dcd1baf59390" }]
checks = [{ command = "cargo test --locked -p pneuma-vault", by = "local" }]
captured = [{ run = "49130201003", job = "rust", test = "pneuma-vault::reads::a_second_delivery_returns_the_original_receipts_and_writes_nothing", report = "587030aee8579cf1b8db6564b184a8524c538e79e688204941920b86f96afe79" },
            { run = "49130201003", job = "rust", test = "pneuma-vault::reads::a_blob_is_live_erased_missing_or_altered", report = "587030aee8579cf1b8db6564b184a8524c538e79e688204941920b86f96afe79" },
            { run = "49130201003", job = "rust", test = "pneuma-vault::reads::an_edited_object_fails_only_its_own_hit_and_an_edited_entry_the_open_time_check", report = "587030aee8579cf1b8db6564b184a8524c538e79e688204941920b86f96afe79" },
            { run = "49130201003", job = "macos" }]

[[claim]]
id = "rule-07-01-close"
says = "Zero unexplained mutants, and CI is green."
artifacts = [{ path = "docs/contracts/vault.md", section = "Mutants", sha256 = "1fb78e762b9f1d1ab71cb7d0785803b17ee93563eaa29e17f301459ec4289244" }, { path = "docs/contracts/vault.md", section = "Readings", sha256 = "9f0b9782074fbad36d14dbe9d5f54a8937a5ac6fd6689eff4903f92b39d9a66c" }, { path = "docs/decisions.md", section = "2026-12-13", sha256 = "0ad52436a13f23b14bd87ec170d50538563abd5772ab71789357ee278ee79365" }, { path = ".cargo/mutants.toml", sha256 = "baffd17337ab7c3d3e095de880748406b2d338ff204e595ae81411fd2a8ac8f7" }, { path = "tools/hand_mutants.toml", sha256 = "1f805c70d60ae1ea76bc63835cd41855f8f21ec8a2d6f7d192bbd08a6edd52e1" }]
checks = [{ command = "cargo mutants -p pneuma-vault", by = "local" }, { command = "python3 -B tools/hand_mutants.py vault:", by = "local" }]
captured = [{ run = "49130201003", job = "rust" },
            { run = "49130201003", job = "vectors" },
            { run = "49130201003", job = "macos" },
            { run = "49130201003", job = "no-network" }]
```
