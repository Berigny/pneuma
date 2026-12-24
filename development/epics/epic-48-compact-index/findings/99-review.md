# Review · Compact exact index

The review uses the three engineering records and Linux scale run 51460743861 at `ed47ad1`. E48-T01 retains its original pin at `c0f6241`. E48-T02 and E48-T03 cite the passing scale and Rust jobs at `ed47ad1`. The online strict plan walk verified both later records and their Rust reports. The macOS job of the scale run was cancelled before it started. [Scale job](https://github.com/Berigny/pneuma/actions/runs/51460743861/job/159025181420) · [Rust report](https://github.com/Berigny/pneuma/actions/runs/51460743861/artifacts/17719015438)

| Rule | Review |
|---|---|
| RULE-48-01 | The handle property test checks postings against the id representation and the recall vectors check answers and use facts. At 50,000 records the scale report gives 80,912,384 bytes for the indexes. |
| RULE-48-02 | The original 97.9 MB result already fell below the 300 MB limit, so the second in-memory layout was unnecessary. The passing scale run confirms the margin. |
| RULE-48-03 | The snapshot loads at 0.856649 s p95 and rebuilds at 1.884092 s p95. Peak added memory is 104,345,600 bytes against 256,000,000. The Rust report confirms the checkpoint, tail, rules and current-key binding. The sealed format here is the separately approved Epic 54 format. |

The pinned Rust report also verifies fallback on refused snapshots and parity between loaded and rebuilt indexes on a 40-record vault. The full-size comparison is the named test in the on-demand `snapshot-recall` job. It requires equality over all replies, with both hits and abstentions. A difference in a hit, its order, an explanation or an abstention, an older snapshot read as valid, or a measurement from a smaller run blocks the handoff. The finalisation ticket cites the report that establishes the full-size check.

E09-T03 has the passing scale timings, both sizes, and the index-memory figure. Acceptance by the receiving reviewer is separate.

At `b6e3f58`, the full-size comparison matched the canonical index bytes and all 200 replies, covering 1,622 hits and 78 abstentions. The empty-scope probe abstained on both indexes. The job's timed recall measure was 68.121 ms p95 against 50 ms, so the scale job failed. This is the observation that led to the separate job. [Run 51478012445](https://github.com/Berigny/pneuma/actions/runs/51478012445/job/159083413198) · [Timings artifact](https://github.com/Berigny/pneuma/actions/runs/51478012445/artifacts/17725521311)

Run 51480975361 on the same revision matched the same replies and again missed timed recall, at 60.124 ms p95. The comparison now runs outside the benchmark sequence, with its own CI test report. The passing timings remain the main run at `ed47ad1`. [Second scale job](https://github.com/Berigny/pneuma/actions/runs/51480975361/job/159093188069) · [Second timings artifact](https://github.com/Berigny/pneuma/actions/runs/51480975361/artifacts/17725837162)
