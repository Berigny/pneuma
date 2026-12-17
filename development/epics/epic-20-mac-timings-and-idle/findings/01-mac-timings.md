# Finding 01 · Gate C's numbers and CER's times are from Linux only

- **Kind** Fact from the foundation plan.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E20-T01, E20-T02, RULE-20-01, RULE-20-02 and CLAIM-20-01.

## What was checked

- [Foundation 5.11](../../../../docs/foundation.md#511-scale-and-timings-gate-c), the measures and their limits.
- "Mac timings" and "The cost of full flushes on a Mac" in [foundation 11](../../../../docs/foundation.md#11-deferred).
- Question 25 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner).
- The `macos` job in [ci.md, section 9](../../../../docs/contracts/ci.md#9-the-macos-job).

## What was found

| Point | What the docs say |
|---|---|
| Where gate C is timed | Release builds on the CI runner (4 cores, Linux), median and p95 in `timings.json`. |
| The limits | Recall p95 50 ms; quote check p95 100 ms; full recount 60 s; capture wait during an idle batch p95 250 ms; erase one 5 s; index load 2 s and rebuild 60 s; verify 60 s; brute-force similarity p95 50 ms; index memory 300 MB. |
| CER's numbers | From a probe of CER's own benchmark on Linux, not macOS. |
| Durable writes | The store's writer, as it came from CER, sets no full-flush pragma. Question 25's default calls `sync_durable` on `store/log.db-wal` after each `commit` and before the receipt, with the store's code unchanged. On macOS, `File::sync_all` is expected to issue `F_FULLFSYNC`. The cost per batch is to be measured on a Mac. |
| The macos job | It checks the build and runs tests. It times nothing and does not test the disk. |

## Consequence

No limit is known to hold on a Mac. [E20-T02](../tickets/E20-T02-mac-timings.md) runs the same binaries on the Mac and marks each limit met or not, and [E20-T01](../tickets/E20-T01-flush-cost.md) measures the flush cost. If full flushes cost too much, question 25's alternative is a full-flush option in `pneuma-store`, through a ticket that keeps every byte the store writes, which is the owner's choice. The store's code is not changed here.
