# E09-T08 · Explain and bound the wait behind idle writes

## Record

```record
trace = "ticket-walk/0"
subject = "task:capture-contention"
context = "epic-09"
goal = "E09-T06 Mac measurements and audit §8.3 item 9. Explain and bound the wait behind idle writes."
commit = "397a375b0bf771e6a89102817bec79cf170cb2e9"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-11"
says = "The harness always measures 200-event contention separately and reports median, p95 and completed work. Tests preserve ordering, progress and durable receipts under interleaving. Smaller batches cannot satisfy the 200-event measure."
artifacts = [
  { path = "crates/pneuma-synth/src/timing/measures.rs", sha256 = "9ef90aa2677d1513a521f877f70a0da646930ab808e55fca5645597bf54f640f" },
  { path = "crates/pneuma-synth/src/timing/mod.rs", sha256 = "88cd05a1f4a28a00bdc1628bf6551fd35dd9d37fea2bd322c046eb7c6d0893a9" },
  { path = "crates/pneuma-synth/src/timing/scale.rs", sha256 = "ce9ab7a38edac23ebf31ed8ad4e13b3508e24d6bd309398d6303491fed37852b" },
  { path = "crates/pneuma-synth/tests/timing.rs", sha256 = "19e3cda011e65317bbe9a9d1ceff35f29ccae9e849396c6b08050bdc416390af" },
  { path = "docs/contracts/synth.md", sha256 = "587ac8177f6907f910e0d73df08a4cb9b28f6f473e2507f0fdc1f8d1bc588f21" },
  { path = "development/epics/epic-09-scale-and-gate-c/findings/04-after-the-fold.md", sha256 = "5c411edf86dd52bd598659bd00265115663796f0edd803cea1e4ba996036b57d" }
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
  { command = "git merge-tree --write-tree d9a19ac b9588c9; hence query explain ready-timings-and-gate-c on a scratch plan with both appended claims", by = "local" }
]
captured = [
  { run = "50720653732", job = "rust", test = "pneuma-synth::timing::capture_wait_only_passes_with_a_complete_series_of_full_200_event_batches", report = "b6091ff318e1ef6ee3a5804750ddc07b6eed1fe8d2e50d9e94da3f9c9e9b5858" },
  { run = "50720653732", job = "rust", test = "pneuma-synth::timing::both_idle_caps_make_progress_and_leave_a_verifiable_log", report = "b6091ff318e1ef6ee3a5804750ddc07b6eed1fe8d2e50d9e94da3f9c9e9b5858" },
  { run = "50720653732", job = "no-network", test = "pneuma-synth::timing::the_driver_runs_every_measure_at_each_size", report = "1ccbe365619113981414715513d9e55a9dc64eeeed2aa08dda455d6c626ae9b8" }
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

| Shard | Artifact case | Mutation | Test case |
|---:|---|---|---|
| 0 | `scale.rs:452:28` | Replace the capture verdict guard with false | A capture row displays its full-batch count |
| 2 | `mod.rs:147:27` | Invert the idle-batch usage guard | Only capture wait advertises the option |
| 3 | `measures.rs:456:62` | Accept equal receipt sequences | Equal idle and capture sequences are refused |
| 4 | `measures.rs:453:17` | Require a prior fault as well as an order fault | A capture receipt that precedes the idle receipt is refused |
| 5 | `mod.rs:187:31` | Replace the idle-batch parser guard with true | Other measures refuse a valid cap of 64 |
| 5 | `measures.rs:449:17` | Require a prior fault as well as a duplicate | A duplicate alone is refused in either batch |
| 5 | `scale.rs:436:29` | Blank times for any capture row or any zero-sample row | A sampled capture and a zero-sample recall keep their times |
| 6 | `measures.rs:448:17` | Require an idle count fault as well as an empty capture | An empty capture is refused even when all idle receipts arrived |
| 6 | `scale.rs:436:45` | Blank times for nonzero capture sample counts | A zero-sample capture is blank and a sampled capture shows its times |

### Combined scale handoff

- **Full capture series.** At 50,000 the original seed-193 vault and its 200 scripted capture attempts produced 93 full idle batches. Repeat that whole window three times from independently opened copies of the same untouched fixture. Check that each copy starts at the same seq and entry hash. Keep the cap at 200 and the existing append, durability and capture order. Export raw attempt timings and receipt counts in trial order. Predeclare the first 200 samples with exactly 200 committed idle events as the judged series. Keep the other full and partial observations with their trial numbers. This measures runtime variation over repeated instances of the original workload. Keep the 64-event experiment off the Gate C path. If the combined run needs 200 samples at 16,000 as well, the observed 25 full batches per window require eight repetitions at that size.
- **Index memory.** The Linux measure subtracts open-vault RSS, 188,477,440 bytes, from RSS after both indexes, 630,566,912 bytes. Its 442,089,472-byte increase includes any allocator pages retained during build. The file sizes of 199,853,717 bytes exact and 2,093,724 bytes similarity describe serialization. The exact index clones a heap-backed record id into every term posting. The similarity builder first collects joined document texts in a vector. On the same Linux workload, record RSS after opening, after exact build and after similarity build, with an exact-only process as a cross-check. Count distinct terms and postings without serializing before the RSS readings. If exact postings dominate, try compact references to one stored record id per document. If similarity temporaries dominate, feed its builder incrementally. Keep the canonical index bytes, query order and erasure checks, then rerun the unchanged two-index RSS measure against 300 MB.
- **Snapshot load.** The existing timing binary reports that no exact-index snapshot is written. The snapshot codec can seal the idempotency map and the thin exact index can serialize its bytes. The exact index still needs a loader and a vault-owned seal and open path. Bring that slice of E15-T01 forward as a prerequisite for the Gate C measure. Seal the applied seq, index identity, rule hashes and checkpoint binding. On open check the newest signed root and tail using the normal vault path, authenticate and decode the snapshot, and rebuild on mismatch. Time disk read, authentication, decode and the actual open-time root check inside the same 2 s measurement. Retain the 60 s rebuild measurement, with a separate stale-snapshot or damaged-root result. Match the loaded index against rebuild bytes and recall vectors. [Foundation §5.11](../../../../docs/foundation.md#511-scale-and-timings-gate-c) · [E15-T01](../../epic-15-recall-in-full/tickets/E15-T01-exact-half.md)
- **Plan integration.** A dry merge of `d9a19ac` and #44 at `b9588c9` conflicts only where both append to the Epic 09 plan. A scratch plan with both original `claims` blocks and their timestamps passed strict validation in Hence. Its explanation of `ready-timings-and-gate-c` cited both completion facts. Preserve those blocks in the real merge. E09-T03 owns the combined Linux run after both PRs are accepted.
