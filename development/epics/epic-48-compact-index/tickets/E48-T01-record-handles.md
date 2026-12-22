# E48-T01 · Store each record id once and point postings at it

## Record

```record
trace = "ticket-walk/0"
subject = "task:record-handles"
context = "epic-48"
goal = "E09 finding 04 and second audit section 2.2. Store each record id once and point postings at it."
commit = "c0f62415ab8c209b6159185469744ec28b4f9520"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-48-01"
says = "Postings refer to records by a dense handle, so each record id is held once. Recall's hits, order, explanations and abstentions are byte-equal to the current index on the same vault, and the 50,000-record scale job reports the new memory figure."
artifacts = [
  { path = "crates/pneuma-recall/src/index.rs", sha256 = "216057eb3c8d3595fdebb7798c3a6b3c86065b487d7fcd86454016b68e4371ae" },
  { path = "crates/pneuma-recall/src/index/snapshot.rs", sha256 = "4def3a4f6bab4ace62362aea873fdcbe28bf92028b30bd6a38b8ed33ab096994" },
  { path = "crates/pneuma-recall/tests/handles.rs", sha256 = "c62180efff5994abd5a02275db9c9415540b07e18d427e1187c7ebe666e540ac" },
  { path = "docs/contracts/recall.md", section = "2.4 Lookup", sha256 = "c4248d2d6fe5ce1209f8ed1338817d9acb5789819356c294f7a58c405b5e356b" },
  { path = ".github/workflows/ci.yml", sha256 = "6347197102806cbfec70dfd6ae8dab4bbdbe82ceb6b978cabf0109fd050c9a5b" }
]
checks = [
  { command = "cargo test --locked -p pneuma-recall", by = "local" },
  { command = "pneuma-time-memory on seed-193 vaults of 2,000 and 8,000 records", by = "local" }
]
captured = [
  { run = "50922538694", job = "rust", test = "pneuma-recall::handles::postings_by_handle_give_what_postings_by_id_gave", report = "d993729d6b0437e8508fbe12be7c96edb7b4cda51fc1b89e20958e1bc3d418f4" },
  { run = "50922538694", job = "rust", test = "pneuma-recall::handles::records_applied_against_id_order_come_back_in_id_order", report = "d993729d6b0437e8508fbe12be7c96edb7b4cda51fc1b89e20958e1bc3d418f4" },
  { run = "50922538694", job = "rust", test = "pneuma-recall::lib::index::snapshot::tests::a_loaded_index_takes_later_records_as_a_rebuild_does", report = "d993729d6b0437e8508fbe12be7c96edb7b4cda51fc1b89e20958e1bc3d418f4" },
  { run = "50922538694", job = "rust", test = "pneuma-recall::lib::index::snapshot::tests::a_built_or_loaded_index_keeps_no_spare_capacity", report = "d993729d6b0437e8508fbe12be7c96edb7b4cda51fc1b89e20958e1bc3d418f4" },
  { run = "50922538694", job = "rust", test = "pneuma-recall::vectors::index_bytes_and_lookups", report = "d993729d6b0437e8508fbe12be7c96edb7b4cda51fc1b89e20958e1bc3d418f4" },
  { run = "50922538694", job = "rust", test = "pneuma-recall::vectors::queries", report = "d993729d6b0437e8508fbe12be7c96edb7b4cda51fc1b89e20958e1bc3d418f4" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** E09 finding 04 and second audit section 2.2. Read the [contract](../epic-48.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Give each held record a dense handle and hold postings as sorted handles in `crates/pneuma-recall/src/index.rs`. Handles follow the order records are applied, which is not id order, so a lookup and the bytes sort the ids a posting names.
2. Keep the snapshot's canonical bytes, or give the new bytes a snapshot version through E44-T01's registry so an older snapshot is rebuilt, never misread.
3. Compare the old and new index on the 2,000-record vault in the `rust` job and on the 50,000-record vault in the `scale` job, and record the memory figure.

## Acceptance criteria

- [ ] RULE-48-01. Postings refer to records by a dense handle, so each record id is held once. Recall's hits, order, explanations and abstentions are byte-equal to the current index on the same vault, and the 50,000-record scale job reports the new memory figure.

## Verification

```sh
hence query explain ready-record-handles development/epics/epic-48-compact-index/epic-48-compact-index.spl
cargo test --locked -p pneuma-recall --test handles
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

Closed on 2026-12-22 at `c0f6241`, where main's [CI run 50922538694](https://github.com/Berigny/pneuma/actions/runs/50922538694) passed every job; the record cites the `rust` job's report for the handle, snapshot and recall vector tests. The mutants workflow passed all eight shards and the hand list on the pull request's head, `e2d23c4`, which a capture cannot cite at this commit. The 50,000-record figure below comes from a `scale` run that concluded failure on two measures this change does not touch, so it is reported here and supports nothing.

`ExactIndex` now holds each record's id once. A held record gets a handle, the next position in a list of ids, and a posting is a sorted `Vec<usize>` of handles. Handles follow the order records are applied, not id order, so `lookup` and `bytes` sort the ids they give; `lookup` now returns `Option<Vec<&RecordId>>` in id order. The bytes, and so the snapshot format `pneuma-exact-index/0`, are unchanged: the recall vectors, which compare bytes and lookups with the Python reference, pass as they were. An erasure clears its handle's slot. Postings and the id list give back spare capacity after a rebuild or a snapshot load.

New tests: `handles::postings_by_handle_give_what_postings_by_id_gave` (a property test against a model of the earlier layout, with ids out of applied order and erasures, checking every lookup and every posting row of the bytes), `handles::records_applied_against_id_order_come_back_in_id_order`, and the unit test `a_loaded_index_takes_later_records_as_a_rebuild_does` (a decoded snapshot, whose handles follow id order, then a record whose id sorts first). Removing the id sort, or the erasure's removal of a handle, fails them.

Measured locally on the owner's Mac (x86_64), on vaults the `pneuma-time-scale` binary of `454e314` built from seed 193, with `pneuma-time-memory`; these are checks and support nothing:

| Records | Indexes' memory at `454e314` | With handles |
|---|---|---|
| 2,000 | 28,233,728 bytes | 10,100,736 bytes |
| 8,000 | 87,719,936 bytes | 22,777,856 bytes |

The figure covers the exact and similarity indexes together, as Gate C's does. Rebuild at 8,000 fell from a median of 1.09 s to 0.83 s, run back to back. Snapshot load did not change (2.32 s and 2.30 s median at 8,000 on this Mac), and is already above 2 s there: [E48-T03](E48-T03-compact-snapshot.md) has to find where load time goes.

The `scale` job, started by hand on this branch at `5d6cc6a` ([run 50815339191](https://github.com/Berigny/pneuma/actions/runs/50815339191), Linux), measured:

| Records | Indexes' memory | Exact index file | Snapshot load, median | Rebuild, median |
|---|---|---|---|---|
| 8,000 | 21,626,880 bytes | 36,557,924 bytes | 0.89 s | 0.30 s |
| 50,000 | 97,939,456 bytes | 199,853,717 bytes | 5.57 s | 2.57 s |

At 50,000 records the indexes take 97.9 MB against Gate C's limit of 300 MB, down from the 442 MB E09-T03 measured before this change, so [E48-T02](E48-T02-compact-postings.md) is not needed for the limit. Snapshot load at 50,000 is 5.57 s against Gate C's 2 s, so E48-T03 is. The run failed for two measures this change does not touch: capture wait was not measured at either size, as E09-T03 records, and recall's p95 at 50,000 was 62 ms against 50 ms, within three times the limit.
