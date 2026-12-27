# Where time goes on a checked read

[The layout-only trial](01-selective-layouts.md) isolates looking up offsets. This additional release test measures the complete **undated projection** on a small throwaway vault. Each batch derives 96 distinct claims again from four captured hook replies, projects them, builds the reader, places one or ten requests from text, looks up rows, checks each selected fact against the vault again and assembles its ID and value. The same accepted fact including its citations must survive the fresh check. Every arm must return the same ordered results. Capture and constructing the vault precede timing.

The ten-request cycle includes a miss on a missing subject, a miss on a wrong relation, an overlapping union, a rare predicate and one broad predicate. The broad request returns 84 of 96 rows. The other requests are narrow. This is a small fixed grammar and a stress on per-row checks against many claims sharing a reply. It excludes subject disambiguation, multi-origin agreement, temporal resolution, any model and process memory. A new projection is charged to each batch even though the synthetic vault stays unchanged.

## Local release measurement

Windows, 20 samples per reader and reuse count. Rotate the initial reader by one and the initial request by seven. Values are nearest-rank p50 and p95 of the **batch mean per read**. The total includes disposal of the projection and index. Selection includes placement. Recheck includes assembling the result. Per-stage medians need not add to the median total.

| Reads per build | Reader | Selection p50 µs | Preparation p50 ms | Recheck p50 ms | Total p50 / p95 ms |
|---:|---|---:|---:|---:|---:|
| 1 | Scan | 3.10 | 42.04 | 0.45 | 43.09 / 76.98 |
| 1 | Original axes | 7.20 | 40.71 | 0.43 | 41.42 / 65.51 |
| 1 | Smallest slice | 2.70 | 40.54 | 0.39 | 41.00 / 71.49 |
| 1 | Columns | 2.50 | 37.36 | 0.40 | 41.88 / 67.25 |
| 1 | Subject order | 2.40 | 38.00 | 0.44 | 38.51 / 74.39 |
| 10 | Scan | 4.51 | 4.53 | 4.10 | 8.73 / 20.21 |
| 10 | Original axes | 6.30 | 4.28 | 4.33 | 8.75 / 15.73 |
| 10 | Smallest slice | 3.25 | 4.51 | 4.60 | 9.13 / 16.09 |
| 10 | Columns | 4.01 | 4.74 | 4.11 | 8.73 / 16.11 |
| 10 | Subject order | 2.82 | 4.39 | 4.19 | 8.70 / 13.28 |

The common work varies by much more than the lookup differences. No stable end-to-end win follows. Count reads between invalidations, measure peak memory and time representative questions over many distinct claims before considering a change. Investigate verifying each shared source once within an immutable read, preserving every citation and rechecking after any change to authority or contents. Never drop a dissenting source on the basis of a fast lookup.

```sh
cargo test --locked --release --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts measure_checked_projection -- --ignored --nocapture
```
