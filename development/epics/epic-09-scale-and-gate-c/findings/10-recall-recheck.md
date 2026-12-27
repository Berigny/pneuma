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
