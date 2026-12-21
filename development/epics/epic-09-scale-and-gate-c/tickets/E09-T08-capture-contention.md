# E09-T08 · Explain and bound the wait behind idle writes

## Record

```record
trace = "ticket-walk/0"
subject = "task:capture-contention"
context = "epic-09"
goal = "E09-T06 Mac measurements and audit §8.3 item 9. Explain and bound the wait behind idle writes."
commit = "d13246f8ac9dcf0c5d58ea8c613171069d1a85bf"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-11"
says = "The harness always measures 200-event contention separately and reports median, p95 and completed work. Tests preserve ordering, progress and durable receipts under interleaving. Smaller batches cannot satisfy the 200-event measure."
artifacts = [
  { path = "crates/pneuma-synth/src/timing/measures.rs", sha256 = "c066f68923aee1339f0d277bfaf5a0a68b8f6a6195db06d05d26f34e57649284" },
  { path = "crates/pneuma-synth/src/timing/mod.rs", sha256 = "80a0f8a00dedaf5c526af4a09fe04374f8152ac1b3247347f0aeff79313b6210" },
  { path = "crates/pneuma-synth/src/timing/scale.rs", sha256 = "1fdb9340f997e6af69eb6d3ed7f01b768da691c4c15fb6a4487ce24b079eed84" },
  { path = "crates/pneuma-synth/tests/timing.rs", sha256 = "50d83bb4031b04b678730bbf149551eff5e1683691afe4673733f08d05910e1e" },
  { path = "docs/contracts/synth.md", sha256 = "2c1ffd38c662bf19e958c6be3e3f01d27578580bad573dfcf14df364b1fdd77c" },
  { path = "development/epics/epic-09-scale-and-gate-c/findings/04-after-the-fold.md", sha256 = "5c411edf86dd52bd598659bd00265115663796f0edd803cea1e4ba996036b57d" },
  { path = ".cargo/mutants.toml", sha256 = "7b53b7b20a16df731812798528f4181601f43c91722970c6c8408a6d7e417c5b" }
]
checks = [
  { command = "hence query explain ready-capture-contention development/epics/epic-09-scale-and-gate-c/epic-09-scale-and-gate-c.spl", by = "local" },
  { command = "gh run download 50599938838 -n timings", by = "local" },
  { command = "gh run download 50720675690 -n timings", by = "local" },
  { command = "cargo clippy --locked -p pneuma-synth --test timing -- -D warnings", by = "local" },
  { command = "cargo fmt --all --check", by = "local" },
  { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" },
  { command = "pneuma-synth-vault --records <16000|50000> --seed 193 --syncs off, then pneuma-time-capture-wait --runs 200 --idle-batch <200|64> on paired copies", by = "local" },
  { command = "gh run download 50724688065 --pattern 'mutants-shard-*'", by = "local" },
  { command = "Replay each of the nine missed artifact diffs individually, then run cargo test --locked --release -j 1 -p pneuma-synth --lib timing:: on restored source", by = "local" },
  { command = "cargo test --locked --release -j 1 -p pneuma-synth --test timing -- --skip the_driver_runs_every_measure_at_each_size --skip the_scale_job_runs_only_nightly_and_by_hand", by = "local" },
  { command = "git merge-tree --write-tree d9a19ac b9588c9; hence query explain ready-timings-and-gate-c on a scratch plan with both appended claims", by = "local" }
]
captured = [
  { run = "50761977960", job = "rust", test = "pneuma-synth::lib::timing::measures::tests::capture_wait_requires_complete_new_and_strictly_ordered_receipts", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-synth::lib::timing::scale::tests::the_table_reports_full_capture_samples_and_leaves_missing_times_blank", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-synth::lib::timing::tests::only_capture_wait_accepts_and_advertises_the_idle_batch_option", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "no-network", test = "pneuma-synth::timing::the_driver_runs_every_measure_at_each_size", report = "4431e7ba501621b8d5bf19de282c52f1d0ca0ea7c134b86076b822aeff91d10e" }
]
```

## Summary

**Role** engineer. **Depends on** E09-T05, E09-T06.

**Origin** E09-T06 Mac measurements and audit §8.3 item 9. Read the [contract](../epic-09.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Separate queue time, idle write, fold and capture costs in the existing timing harness. Reproduce the 16,000 case and take a 50,000 sample with the same workload.
2. Compare the required 200-event run with a separately labelled 64-event experiment. Try scheduling changes that preserve the original workload, durability barriers and fair progress. Report the tail and starvation as well as the median.
3. Keep a failing 200-event run visible. Send settings to E20-T03 and any change of the measured workload to the owner. E09-T03 owns the official result.

## Acceptance criteria

- [ ] RULE-09-11. The harness always measures 200-event contention separately and reports median, p95 and completed work. Tests preserve ordering, progress and durable receipts under interleaving. Smaller batches cannot satisfy the 200-event measure.

## Verification

```sh
hence query explain ready-capture-contention development/epics/epic-09-scale-and-gate-c/epic-09-scale-and-gate-c.spl
cargo test --locked -p pneuma-synth
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

The implementation is pinned at `397a375`. The debug and release tests passed in the `rust` job. The `no-network` release job also passed. The new tests check that partial batches and the 64-event experiment cannot earn a passing 200-event verdict. They exercise both scheduling settings, then reopen the vault and verify the appended records. [CI run 50720653732](https://github.com/Berigny/pneuma/actions/runs/50720653732)

### Windows comparison

The local release check used seed 193 and 200 capture attempts per sample. Fixture preparation used the generator's syncs-off option. The measured idle writes and captures used the normal synced path. Each cap started from a copy of the same fixture.

| Records | Batch cap | Full batches | Full median | Full p95 | All-attempt p95 | Idle events written | Capture records written | Events due at end |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 16,000 | 200 | 25 | 570 ms | 643 ms | 579 ms | 5,867 | 978 | 1 |
| 16,000 | 64 | 86 | 107 ms | 476 ms | 467 ms | 5,713 | 978 | 1 |
| 50,000 | 200 | 93 | 814 ms | 966 ms | 885 ms | 18,945 | 975 | 1 |
| 50,000 | 64 | 200 | 160 ms | 624 ms | 624 ms | 12,800 | 975 | 6,043 |

The full 200-event batches spent 565 ms at p95 in the queue at 16,000 and 811 ms at 50,000. Most of that time was the idle write. At 50,000 the 64-event experiment lowered the all-attempt p95 by 261 ms and left 6,042 more events due at the end. The progress check covered 200 captures. Sustained arrivals and power-loss durability remain untested here. [E20-T03](../../epic-20-mac-timings-and-idle/tickets/E20-T03-idle-pass-spike.md) takes the latency and backlog figures for its scheduler comparison.

### Gate C

The standalone Linux rerun at `397a375` observed 242.428 ms p95 at 16,000 records over 25 full batches and 177.850 ms p95 at 50,000 over 93 full batches. Each run attempted 200 captures. The report marks both capture cells `not-measured` because the full series was short. The largest observed waits behind full batches were 252.635 ms and 382.432 ms, respectively. [Scale job](https://github.com/Berigny/pneuma/actions/runs/50720675690/job/156511937039) · [Timing artifact](https://github.com/Berigny/pneuma/actions/runs/50720675690/artifacts/17405862166)

At 50,000, full verification took 12.065 s and recount took 3.771 s. Index memory reached 442,089,472 bytes against the 300,000,000-byte limit. Snapshot load stayed unmeasured. The scale job failed. [E09-T03](E09-T03-timings-and-gate-c.md) owns the combined result with indexed verification.

### Mutation follow-up

The earlier results and pin are retained at `d9a19ac`. Ordinary CI passed on that revision. The pull request mutation run found nine survivors. Each case below is the original artifact's file, line and column. The local replay applied each mutation separately, using the same operators in the receipt check after it moved into a private function. Each mutation compiled and failed its focused test. [Earlier pin and results](https://github.com/Berigny/pneuma/blob/d9a19ac125200aafbad44695cf47f3ee9a1cf31b/development/epics/epic-09-scale-and-gate-c/tickets/E09-T08-capture-contention.md) · [Ordinary CI](https://github.com/Berigny/pneuma/actions/runs/50724688198) · [Failed mutation run](https://github.com/Berigny/pneuma/actions/runs/50724688065)

| Original shard | Original artifact case | Test case | Caught in rerun |
|---:|---|---|---|
| 0 | `scale.rs:452:28` | A capture row displays its full-batch count | Shard 1, `scale.rs:452:28`, guard false |
| 2 | `mod.rs:147:27` | Only capture wait advertises the option | Shard 2, `mod.rs:147:27`, `==` to `!=` |
| 3 | `measures.rs:456:62` | Equal idle and capture sequences are refused | Shard 2, `measures.rs:379:54`, `<` to `<=` |
| 4 | `measures.rs:453:17` | A capture receipt that precedes the idle receipt is refused | Shard 3, `measures.rs:376:9`, `\|\|` to `&&` |
| 5 | `mod.rs:187:31` | Other measures refuse a valid cap of 64 | Shard 5, `mod.rs:187:31`, guard true |
| 5 | `measures.rs:449:17` | A duplicate alone is refused in either batch | Shard 4, `measures.rs:375:9`, `\|\|` to `&&` |
| 5 | `scale.rs:436:29` | A sampled capture and a zero-sample recall keep their times | Shard 6, `scale.rs:436:29`, `&&` to `\|\|` |
| 6 | `measures.rs:448:17` | An empty capture is refused even when all idle receipts arrived | Shard 5, `measures.rs:374:9`, `\|\|` to `&&` |
| 6 | `scale.rs:436:45` | A zero-sample capture is blank and a sampled capture shows its times | Shard 7, `scale.rs:436:45`, `==` to `!=` |

The follow-up is pinned at `4cd0d8a`. The eight pull request shards caught 32 mutants with zero misses and zero timeouts. The compiler rejected two substitutions. `Args` has no default for the replacement parse result and the changed comparison after an integer cast parsed as generic arguments. The hand-list job passed. Ordinary CI passed debug, release, no-network and vector checks. Windows passed the three focused library tests and 21 timing integration tests. The two excluded Windows tests check the full scale driver with its platform RSS reader and the workflow source with LF line endings. [Passing mutation run](https://github.com/Berigny/pneuma/actions/runs/50736189179) · [Passing ordinary CI](https://github.com/Berigny/pneuma/actions/runs/50736184052)

### Combined scale handoff

- **Full capture series.** At 50,000 the original seed-193 vault and its 200 scripted capture attempts produced 93 full idle batches. Save the fixture at the original pre-capture point, immediately after the scale driver's checkpoint measure. Run the first window as before and run two further windows on independently opened copies of that fixture. Check the starting seq and entry hash in each trial. The recount and erase measures continue from the first trial's vault. Keep the cap at 200 and the existing append, durability and capture order. Export raw attempt timings and receipt counts in trial order. Predeclare the first 200 samples with exactly 200 committed idle events as the judged series. Compute the median and p95 over those individual timings. Keep the other full and partial observations with their trial numbers. This measures runtime variation over repeated instances of the original workload. Keep the 64-event experiment off the Gate C path. If the combined run needs 200 samples at 16,000 as well, the observed 25 full batches per window require eight repetitions at that size.
- **Index memory.** The Linux measure subtracts open-vault RSS, 188,477,440 bytes, from RSS after both indexes, 630,566,912 bytes. Its 442,089,472-byte increase includes any allocator pages retained during build. The file sizes of 199,853,717 bytes exact and 2,093,724 bytes similarity describe serialization. The exact index clones a heap-backed record id into every term posting. The similarity builder first collects joined document texts in a vector. On the same Linux workload, record RSS after opening, after exact build and after similarity build, with an exact-only process as a cross-check. Count distinct terms and postings without serializing before the RSS readings. If exact postings dominate, try compact references to one stored record id per document. If similarity temporaries dominate, feed its builder incrementally. Keep the canonical index bytes, query order and erasure checks, then rerun the unchanged two-index RSS measure against 300 MB.
- **Snapshot load.** The existing timing binary reports that no exact-index snapshot is written. The snapshot codec can seal the idempotency map and the thin exact index can serialize its bytes. The exact index still needs a loader and a vault-owned seal and open path. Bring that slice of E15-T01 forward as a prerequisite for the Gate C measure. Build the checkpoint and sealed snapshot on a separate copy outside the timer. Seal the applied seq, index identity, rule hashes and checkpoint binding. On open check the newest signed root and tail using the normal vault path, authenticate and decode the snapshot, and rebuild on mismatch. Time disk read, authentication, decode and the actual open-time root check inside the same 2 s measurement. Give load and rebuild separate verdicts and require both in the scale driver's pass condition. Match the loaded index against rebuild bytes and recall vectors. Exercise stale snapshots and damaged roots separately. [Foundation §5.11](../../../../docs/foundation.md#511-scale-and-timings-gate-c) · [E15-T01](../../epic-15-recall-in-full/tickets/E15-T01-exact-half.md)
- **Plan integration.** A dry merge of `d9a19ac` and #44 at `b9588c9` conflicts only where both append to the Epic 09 plan. A scratch plan with both original `claims` blocks and their timestamps passed strict validation in Hence. Its explanation of `ready-timings-and-gate-c` cited both completion facts. Preserve those blocks in the real merge. E09-T03 owns the combined Linux run after both PRs are accepted.

### Recheck with snapshot load

At `d13246f`, the three named Rust cases and the no-network scale-driver case passed with snapshot load in the same timing harness. The earlier mutation follow-up covers the contention changes at `4cd0d8a`. The combined 50,000-record result still belongs to E09-T03. [CI run 50761977960](https://github.com/Berigny/pneuma/actions/runs/50761977960)
