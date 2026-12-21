# Recheck the bottleneck after the layered fold

[The decision](../../../../docs/decisions.md#2026-12-18) kept all limits. [E09-T06](../tickets/E09-T06-layered-fold.md) pins the change at `d7120ae` and records the Mac measurements separately. The 8,000-record recount fell from 440 s to 3.4 s on that machine. At 16,000 the capture wait still reached 303 ms at p95. Neither measurement establishes the Linux result at 50,000.

[Scheduled job 156132339838](https://github.com/Berigny/pneuma/actions/runs/50599938838/job/156132339838) at `fa99c75` reached every size. In its [timings artifact](https://github.com/Berigny/pneuma/actions/runs/50599938838/artifacts/17355109229), the 50,000-record verification took 15.497 s, with zero findings, and recount took 5.065 s. The reported limit miss was resident index memory at 441,995,264 bytes against 300,000,000. Index load stayed unmeasured because there was no snapshot.

| Records | Capture p95 over all attempts | Full idle batches out of 200 attempts | p95 behind a full idle batch |
|---:|---:|---:|---|
| 2,000 | 12.087 ms | 2 | Unreported |
| 4,000 | 22.869 ms | 6 | Unreported |
| 8,000 | 78.975 ms | 12 | Unreported |
| 16,000 | 98.999 ms | 25 | Unreported |
| 50,000 | 178.518 ms | 93 | Unreported |

The archived line classified the pooled capture percentile. E09-T08 reports the 200-event series directly and keeps the smaller samples for comparison. E09-T03 owns the next combined Gate C result.

The December decision names E09-T07. Trace `recompute.rs` through `verify_written` in `replay.rs` before assuming the remaining cost. E09-T08 covers the independent wait behind a busy writer. E09-T03 reruns both together. A change to checkpoint trust, the 200-event workload or a limit requires a separate decision.
