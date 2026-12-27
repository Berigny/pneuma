# Gate C follow-up · exact recall tail

The [scheduled scale run](https://github.com/Berigny/pneuma/actions/runs/51922841396/job/160533955022) at `ee518f72` failed the 50 ms exact recall limit. This triggers [E09-T03's recheck](../tickets/E09-T03-timings-and-gate-c.md). The accepted snapshot handoff and earlier passing measurements remain historical evidence.

| Records | Median ms | p95 ms | Answered | Hits |
|---:|---:|---:|---:|---:|
| 2,000 | 0.567 | 3.154 | 200 | 1,656 |
| 4,000 | 1.123 | 4.845 | 200 | 1,812 |
| 8,000 | 1.642 | 10.809 | 200 | 1,563 |
| 16,000 | 5.385 | 19.108 | 200 | 1,745 |
| 50,000 | 4.317 | 85.429 | 200 | 1,622 |

The [earlier scheduled run](https://github.com/Berigny/pneuma/actions/runs/51759201243) measured 63.189 ms p95 for the same 1,622 hits at 50,000. The [pinned pass](https://github.com/Berigny/pneuma/actions/runs/51788461070) measured 30.694 ms. No workspace crate, lock file or toolchain change separates that passing pin from the latest failed scale revision. The tail varies. Runner effects and individual query costs remain unresolved. A passing median cannot excuse that tail. At 50,000 the later capture wait p95 was 170.839 ms within 250 ms with all 200 full 200-event batches.

The [timing loop](../../../../crates/pneuma-synth/src/timing/measures.rs) prepares the fold and index before timing each recall including verification. It cycles four filters and three word counts. The aggregate report cannot identify which calls were slow. Preserve all samples, order, filters and close checks. On a matched repeat examine the high-cost filter and word-count groups separately from setup. Keep the full size sequence, 50 ms limit and original 200-event comparison. Read the actual scheduled or manual artefact before changing the reviewer finding. A chat prototype does not change this path.

Hence 0.7.0 recorded the failed scale condition. The independent reviewer still needs both claims and a recheck under the existing [plan](../epic-09-scale-and-gate-c.spl).

## Subsequent scale pass

On December 27 the next [scheduled scale job](https://github.com/Berigny/pneuma/actions/runs/52083587487/job/161045776107) at `fcccde2` passed on Linux. The complete size sequence at 2,000, 4,000, 8,000, 16,000 and 50,000 records produced recall p95 of 2.752, 3.856, 5.090, 13.662 and 49.911 ms. At 50,000 all 200 queries ran and returned 1,622 hits. Capture wait p95 was 196.961 ms across all 200 full 200-event batches. Snapshot load p95 was 1.197154 s with 101,818,368 peak added bytes. Reported index memory was 96,260,096 bytes. The separate index rebuild p95 was 2.240036 s.

All 37 bounded measures were within limit and 11 were report-only. The [timings archive](https://github.com/Berigny/pneuma/actions/runs/52083587487/artifacts/17966053417) matched GitHub's SHA-256. The extracted timings.json digest was `727b96950a5c82903ef0eec441742b93dd0e8204aed1b9a949762d176f638251`.

The recall margin is 89 microseconds. This is a passing measurement with the original limits. It cannot establish that the tail is stable or that the experiment improved production timing. The parent workflow failed the existing repository text check on two uploaded binaries. Preserve the failed measurement and take both runs to the Gate C reviewer. No amendment or new ticket closure follows from a single green job.
