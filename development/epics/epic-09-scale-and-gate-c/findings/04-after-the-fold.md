# Recheck the bottleneck after the layered fold

[The decision](../../../../docs/decisions.md#2026-12-18) kept all limits. [E09-T06](../tickets/E09-T06-layered-fold.md) pins the change at `d7120ae` and records the Mac measurements separately. The 8,000-record recount fell from 440 s to 3.4 s on that machine. At 16,000 the capture wait still reached 303 ms at p95. Neither measurement establishes the Linux result at 50,000.

[Scheduled job 156132339838](https://github.com/Berigny/pneuma/actions/runs/50599938838/job/156132339838) at `fa99c75` failed its measurement step after the fold landed. It uploaded the table. The job conclusion alone cannot identify the slow measure. Retrieve the per-size lines and timing artifact before attributing the failure. Preserve timeouts and missing cells.

The December decision names E09-T07. Trace `recompute.rs` through `verify_written` in `replay.rs` before assuming the remaining cost. E09-T08 covers the independent wait behind a busy writer. E09-T03 reruns both together. A change to checkpoint trust, the 200-event workload or a limit requires a separate decision.
