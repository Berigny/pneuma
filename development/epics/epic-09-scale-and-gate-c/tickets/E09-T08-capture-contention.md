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
  { command = "pneuma-synth-vault --records <16000|50000> --seed 193 --syncs off, then pneuma-time-capture-wait --runs 200 --idle-batch <200|64> on paired copies", by = "local" }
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
