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

- [x] RULE-07-03. Batch, duplicate, stale-heads, rule-set-record and fault-point tests pass on MemLog and SqliteLog.
- [x] RULE-07-03. The counting seam shows sync_durable before every receipt.
- [x] RULE-07-03. Retries succeed only on identical bytes.
- [x] RULE-07-09. Under a clock that repeats, steps back or moves less than a millisecond, no two batches share a `received_at`.
- [x] RULE-07-01. Zero unexplained mutants, CI is green, and question 25's default is recorded in `docs/decisions.md`.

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

Done on 2026-12-13. Built part 2's first half of `docs/contracts/vault.md` (sections 7 and 8) and, in `crates/pneuma-vault`, `Vault::init`, `open` and `reopen` over CER's `MemLog` and `SqliteLog` (`Ledger`), the rule-set records written at init and again at an open only for a new hash, `write_capture` and `append_events` as one `commit` each, with `if_heads` for kinds that replace their `prev`, the batch clock that opens each batch past the last batch's `received_at` or refuses with `clock-behind`, `sync_durable` on `store/log.db-wal` after each commit and before any receipt, `FaultPoint::batch` at each `BatchStep`, the start-up sweep of orphan blobs and their data keys, and retries that succeed only on identical bytes. CER is a new dependency at its pinned commit, unchanged. The vault takes rule-set records from its caller, so it does not depend on the rule engine. Six error codes are added: `clock-behind`, `blob-differs`, `blob-mismatch`, `record`, `foreign-file` and `store`. The contract records eleven readings (9 to 19), among them that a blob lies in a folder named by its record id, `blobs/<record>/<blob id>`, which departs from the foundation's flat layout; `docs/decisions.md` lists them and takes question 25's default. The tests in `tests/writes.rs` and `tests/clock.rs` run on both logs. A local `cargo mutants -p pneuma-vault` tested 322 mutants: 236 caught, 86 unviable, none missed and no timeouts, with no exclusions; the first run's three misses were test gaps, closed as the contract's "cargo-mutants" section says. Two hand mutants of the batch clock are in `tools/hand_mutants.toml`, and all five of the vault's are killed. **Closed on 2026-12-13.** Merged in `9f0cdef` from [pull request #5](https://github.com/Berigny/pneuma/pull/5), together with E42-T10's; CI run 49110570853 passed 10 of 10 jobs there. The record is pinned at that commit, and each claim cites the tests that show it from the `rust` job's report, with the report's sha256 pinned; `plan_walk.py --strict` found each passed. The close claim cites the jobs that run the vault's tests, `macos` among them for Apple's path. The pull request's `mutants` workflow, run 49106901050 at `7e2ef43`, whose vault crate is the merge's, passed every shard over the changed lines and all hand mutants; the checker admits only `ci.yml` jobs until [E42-T13](../../epic-42-plan-with-own-logic/tickets/E42-T13-mutants-capture.md), so it is named here.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:vault-writes"
context = "epic-07"
goal = "Open the vault over a CER log, write rule sets and every batch whole, past the last batch's time and durable before its receipt, and leave a vault that opens after a stop at any step."
commit = "9f0cdef4235fcd5484e40732305a7707448ff5d3"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-07-03-batches"
says = "Batch, duplicate, stale-heads, rule-set-record and fault-point tests pass on MemLog and SqliteLog."
artifacts = [{ path = "docs/contracts/vault.md", section = "7. Init and open", sha256 = "c715e47fe7b3ec7d7b582e574c1f5ae3651a8d23ffb2fc9022f9820bd032c4a5" }, { path = "docs/contracts/vault.md", section = "8. Batches", sha256 = "cfdbfb6032258b751b7465867688929fa054b6aec8019e298adadea01c045a9a" }, { path = "crates/pneuma-vault/src/vault.rs", sha256 = "1d1ab3f89015d5a7612eb8737e8ae9f7a1d1cbe0977d321cb89ae64ca265b012" }, { path = "crates/pneuma-vault/src/ledger.rs", sha256 = "149354ff0dfe3e54135889786d9cf4a26b0e0e42e928470f8eea3578461c216b" }, { path = "crates/pneuma-vault/src/sweep.rs", sha256 = "938042d174d873367468975b383047bd3d3dfa5618317af418da3ca96ade4c09" }, { path = "crates/pneuma-vault/tests/writes.rs", sha256 = "8f01fa7f5252ef74b15e1ffd67d3d6f5f11af9ce4f9bfff95ff16680533d2900" }, { path = "crates/pneuma-vault/tests/common/writes.rs", sha256 = "a57862adfdfe73d3c796a9f98742def3b81a038ab4d228dc37d49e57c1694efd" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test writes", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- deletes", by = "local" }]
captured = [{ run = "49110570853", job = "rust", test = "pneuma-vault::writes::a_capture_is_one_batch_with_its_blobs_and_data_keys", report = "c48853b864e6c78bbc5b7ecd160862968949f1ad8e44c8ac80baf74d75b46ecd" },
            { run = "49110570853", job = "rust", test = "pneuma-vault::writes::a_deterministic_event_run_again_is_a_duplicate_and_success", report = "c48853b864e6c78bbc5b7ecd160862968949f1ad8e44c8ac80baf74d75b46ecd" },
            { run = "49110570853", job = "rust", test = "pneuma-vault::writes::stale_heads_give_s_stale_heads_never_a_fork", report = "c48853b864e6c78bbc5b7ecd160862968949f1ad8e44c8ac80baf74d75b46ecd" },
            { run = "49110570853", job = "rust", test = "pneuma-vault::writes::rule_sets_are_written_at_init_and_again_only_for_a_new_hash", report = "c48853b864e6c78bbc5b7ecd160862968949f1ad8e44c8ac80baf74d75b46ecd" },
            { run = "49110570853", job = "rust", test = "pneuma-vault::writes::a_fault_at_each_step_of_a_batch_leaves_a_vault_that_opens_and_verifies", report = "c48853b864e6c78bbc5b7ecd160862968949f1ad8e44c8ac80baf74d75b46ecd" },
            { run = "49110570853", job = "scan" }]

[[claim]]
id = "rule-07-03-durable"
says = "The counting seam shows sync_durable before every receipt."
artifacts = [{ path = "docs/contracts/vault.md", section = "8.4 Durable after commit", sha256 = "6440a1322840163e9404828f285f41e7a9d0d924dd4b54decfdd07f19e8e3f65" }, { path = "crates/pneuma-vault/src/vault.rs", sha256 = "1d1ab3f89015d5a7612eb8737e8ae9f7a1d1cbe0977d321cb89ae64ca265b012" }, { path = "crates/pneuma-vault/tests/writes.rs", sha256 = "8f01fa7f5252ef74b15e1ffd67d3d6f5f11af9ce4f9bfff95ff16680533d2900" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test writes sync_durable", by = "local" }]
captured = [{ run = "49110570853", job = "rust", test = "pneuma-vault::writes::sync_durable_runs_after_every_commit_and_before_any_receipt", report = "c48853b864e6c78bbc5b7ecd160862968949f1ad8e44c8ac80baf74d75b46ecd" },
            { run = "49110570853", job = "macos" }]

[[claim]]
id = "rule-07-03-retries"
says = "Retries succeed only on identical bytes."
artifacts = [{ path = "docs/contracts/vault.md", section = "8.6 Fault points and retries", sha256 = "00607f7baaf840172c5e76dc8267c72dc4b1e6464b39c6bad7855914e63ccc58" }, { path = "crates/pneuma-vault/src/vault.rs", sha256 = "1d1ab3f89015d5a7612eb8737e8ae9f7a1d1cbe0977d321cb89ae64ca265b012" }, { path = "crates/pneuma-vault/tests/writes.rs", sha256 = "8f01fa7f5252ef74b15e1ffd67d3d6f5f11af9ce4f9bfff95ff16680533d2900" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test writes retries", by = "local" }]
captured = [{ run = "49110570853", job = "rust", test = "pneuma-vault::writes::retries_succeed_only_on_identical_bytes", report = "c48853b864e6c78bbc5b7ecd160862968949f1ad8e44c8ac80baf74d75b46ecd" }]

[[claim]]
id = "rule-07-09-times"
says = "Under a clock that repeats, steps back or moves less than a millisecond, no two batches share a received_at."
artifacts = [{ path = "docs/contracts/vault.md", section = "8.3 Batch times", sha256 = "ab733c639c75afa2010748c661f3993d47571ca0d8bedf0dfc019a5f1cc1e04e" }, { path = "crates/pneuma-vault/src/gate.rs", sha256 = "d5889e2b9f2eea166cb477bf2030aee45c222b41a0dd76f59f3c2f6fd27a40b4" }, { path = "crates/pneuma-vault/tests/clock.rs", sha256 = "008a7616786813fc99f006f08b16871bd460662b45086f9034079ed62f4d2bb5" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test clock", by = "local" }]
captured = [{ run = "49110570853", job = "rust", test = "pneuma-vault::clock::no_two_batches_share_a_received_at_under_a_clock_that_repeats_steps_back_or_moves_too_little", report = "c48853b864e6c78bbc5b7ecd160862968949f1ad8e44c8ac80baf74d75b46ecd" },
            { run = "49110570853", job = "rust", test = "pneuma-vault::clock::a_batch_whose_clock_never_passes_the_last_is_refused_and_writes_nothing", report = "c48853b864e6c78bbc5b7ecd160862968949f1ad8e44c8ac80baf74d75b46ecd" }]

[[claim]]
id = "rule-07-01-close"
says = "Zero unexplained mutants, CI is green, and question 25's default is recorded in docs/decisions.md."
artifacts = [{ path = "docs/contracts/vault.md", section = "Mutants", sha256 = "b4362cdead8b533b5ac53ca2db5e2829de4b8a920111c775aa82d5c195e8acab" }, { path = "docs/contracts/vault.md", section = "Readings", sha256 = "a2894a29bf9a1eef52c1329a4f627f2befa4b69754bf8f83765ab7702b907da9" }, { path = "docs/decisions.md", section = "2026-12-13", sha256 = "ff87dc1373433a4cc11dbd6a26c93c752fc5d192eccd64f739a5094b69d3982d" }, { path = ".cargo/mutants.toml", sha256 = "4427fcc5ac5e0b3bc511a1458e2ae66fa6a595f2cefeeab1c1a3ba895104674c" }, { path = "tools/hand_mutants.toml", sha256 = "f87eb6945f3eafa09aa52aa558f440dd93ac87a0bc8da7022dad6a6b029da80a" }]
checks = [{ command = "cargo mutants -p pneuma-vault", by = "local" }, { command = "python3 -B tools/hand_mutants.py vault:", by = "local" }]
captured = [{ run = "49110570853", job = "rust" },
            { run = "49110570853", job = "vectors" },
            { run = "49110570853", job = "macos" },
            { run = "49110570853", job = "no-network" }]
```
