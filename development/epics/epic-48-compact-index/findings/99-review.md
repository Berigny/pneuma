# Review · Compact exact index

The review uses the three engineering records and Linux scale run 51460743861 at `ed47ad1`. E48-T01 retains its original pin at `c0f6241`. E48-T02 and E48-T03 cite the passing scale and Rust jobs at `ed47ad1`. The online strict plan walk verified both later records and their Rust reports. The macOS job of the scale run was cancelled before it started. [Scale job](https://github.com/Berigny/pneuma/actions/runs/51460743861/job/159025181420) · [Rust report](https://github.com/Berigny/pneuma/actions/runs/51460743861/artifacts/17719015438)

| Rule | Review |
|---|---|
| RULE-48-01 | The handle property test checks postings against the id representation and the recall vectors check answers and use facts. At 50,000 records the scale report gives 80,912,384 bytes for the indexes. |
| RULE-48-02 | The original 97.9 MB result already fell below the 300 MB limit, so the second in-memory layout was unnecessary. The passing scale run confirms the margin. |
| RULE-48-03 | The snapshot loads at 0.856649 s p95 and rebuilds at 1.884092 s p95. Peak added memory is 104,345,600 bytes against 256,000,000. The Rust report confirms the checkpoint, tail, rules and current-key binding. The sealed format here is the separately approved Epic 54 format. |

The pinned Rust report also verifies fallback on refused snapshots and parity between loaded and rebuilt indexes on a 40-record vault. The scale timings alone do not compare full recall replies over the 50,000-record vault. The index measurement now reports a separate comparison on that vault. The handoff waits for a CI artifact with a completed comparison and answers exercising both a hit and an abstention. A difference in a hit, its order, an explanation or an abstention, an older snapshot read as valid, or a measurement from a smaller run blocks the handoff.

E09-T03 has the passing scale timings, both sizes, and the index-memory figure. Acceptance by the receiving reviewer is separate.
