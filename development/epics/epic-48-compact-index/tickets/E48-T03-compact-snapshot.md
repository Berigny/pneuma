# E48-T03 · Load the compact index's snapshot within Gate C's limits

## Record

```record
trace = "ticket-walk/0"
subject = "task:compact-snapshot"
context = "epic-48"
goal = "E09-T09's Result and second audit section 2.3. Load the compact index's snapshot within Gate C's limits."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-48-03"
says = "The sealed snapshot of the compact index loads within 2 s and rebuilds within 60 s at 50,000 records, with peak memory during load reported and within the limit, and the open-time checks of E09-T09 unchanged."
artifacts = [
  { path = "crates/pneuma-recall/src/index/snapshot.rs" },
  { path = "crates/pneuma-synth/src/timing/measures.rs" },
  { path = "crates/pneuma-vault/src/reads.rs" },
  { path = "crates/pneuma-vault/src/hits.rs" },
  { path = "crates/pneuma-profile/src/log.rs" },
  { path = "crates/pneuma-profile/tests/api.rs" }
]
```

## Summary

**Role** engineer. **Depends on** [E48-T01](E48-T01-record-handles.md).

**Origin** E09-T09's Result and second audit section 2.3. Read the [contract](../epic-48.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Measure load time and peak memory during load in the `scale` job.
2. Only if the peak is over, read the snapshot in fixed chunks so ciphertext, plaintext and the built index are not all held at once.
3. Keep E09-T09's binding of the checked checkpoint, head, rule hashes and key inventory.

## Acceptance criteria

- [ ] RULE-48-03. The sealed snapshot of the compact index loads within 2 s and rebuilds within 60 s at 50,000 records, with peak memory during load reported and within the limit, and the open-time checks of E09-T09 unchanged.

## Verification

```sh
hence query explain ready-compact-snapshot development/epics/epic-48-compact-index/epic-48-compact-index.spl
cargo test --locked -p pneuma-vault an_index_snapshot_binds_the_checked_root_tail_rules_and_current_key
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

Implemented on 2026-12-22, not yet closed: no CI run has passed on it, so the record stays unpinned.

**Where load time went.** Gate C's load sample is the vault's whole open, its checked root and tail included, then the snapshot's read, authentication and decode (synth contract, section 10.2). Timed in phases on the owner's Mac on the seed-193 vault of 8,000 records, a load took 2.43 s: 1.78 s reading the log, of which 0.87 s was the fact log sealing each record a second time; 0.15 s for the start-up sweep; 0.08 s reading and authenticating the snapshot; 0.2 s decoding it. So task 2's chunked read would not have helped, and the owner chose on 2026-12-22 to speed up the open while keeping every check.

**What changed.**

- `pneuma-profile`: `ReadItem::new` checks that a record's object hashes to the item's id, once, and gives the item back, whole, when it does not. `MemFactLog::push_read` takes a `ReadItem` and refuses the rest as `push` does. `push` seals the record again, repeating CER's object check and the profile check that the vault's read has already passed. The test `api::a_read_item_is_refused_and_taken_as_push_refuses_and_takes_it` runs every refusal case of T17 through both and compares the logs.
- `pneuma-vault`: each chunk of 1024 lines is read on up to eight threads, as many as the machine has cores. Each line's reading is its own: the entry parsed and hashed for the chain, CER's object check, the profile check, and the `ReadItem`. The readings are then applied one by one in log order, as before. The chain check takes the entry's hash from the reading.
- `pneuma-recall`: the snapshot's posting rows are decoded on up to eight threads against the held documents, then taken in the bytes' order. The order checks and refusals are those of the one-thread decode.
- `pneuma-synth`: on Linux, the load measure reports `peak_resident_bytes` and `peak_added_bytes`. It resets `VmHWM` through `/proc/self/clear_refs` before each sample, outside the timer. The figures are report only.

The bytes of every file and record are unchanged. The workspace's 1,394 tests pass locally, with fmt and clippy clean.

Measured locally on the owner's Mac (x86_64, 16 cores), with `pneuma-time-index --runs 3` on the seed-193 vault of 8,000 records; these are checks and support nothing:

| Step | Load median |
|---|---|
| Before | 2.43 s |
| Fact log hashing once (`push_read`) | 1.77 s |
| And each chunk read on its cores | 1.23 s |
| And entry hashes in the parallel read | 1.01 s |
| And `ReadItem` made in the parallel read | 0.79 s |
| And the snapshot's rows decoded on its cores | 0.68 to 0.70 s |

The `scale` job measures 50,000 records on Linux, whose runner has four cores.
