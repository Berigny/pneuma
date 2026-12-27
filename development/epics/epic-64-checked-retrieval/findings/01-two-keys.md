# E64-T01 · Two sorted keys ablation

The two-key reader keeps the existing subject-first order. When a query has a subject bound, it calls the original subject reader, which can also narrow the predicate for an exact subject. With a predicate bound and no subject bound it binary-searches a second sorted list of `(predicate, offset)`, checks any place and start-day bounds on those rows, and returns ascending offsets. An exact predicate already yields offsets in order. With neither key bound it uses the scan. All three readers complete each region before taking the ordered union. [Ablation](../../../../spikes/lasting-facts/tests/selective_layouts/two_keys.rs) · [Original comparison](01-selective-layouts.md)

The 99-row checked panel and the 10,000- and 50,000-offset repeated panels reuse the original fixture construction. The large panels repeat 241 checked undated templates. Multiplicity models load and supplies no additional corroboration. The original 20-probe selective mix still spends 10% of reads on predicate-only lookups. The stress mix cycles through rare place only, rare predicate only, exact subject, an exact place–subject–predicate intersection, and a three-region union. The union has a place-only leg and two restricted legs that overlap on the joint claim. The checked panel adds an exact start-day-only probe to each cycle. The stress assertions require every probe to return at least one row and at most one fifth of the table. Unrestricted, missing and reversed bounds and empty unions are correctness controls. [Fixtures and query construction](../../../../spikes/lasting-facts/tests/selective_layouts.rs)

Before timing a mix, the test compares every ordered offset against the scan on the same rows. Each cell uses 24 samples with the three readers rotating through the three run positions eight times each. Each sample builds once and answers either one or 1,000 probes. The starting probe advances by seven across samples. Release timings on Windows 11 with Rust 1.100.1 used one test thread. The lookup interval includes ordered result materialization and disposal. Percentiles are nearest-rank. The 1,000-read p95 describes the per-read average of each batch. Amortized cost adds the build to that batch before dividing. Query construction, row preparation, source verification and serving are outside the timers.

The scan adds zero logical bytes. The two-key order charges 44 bytes for each subject-first entry and 12 for each predicate entry, totaling 56 bytes per row. Axes charges the same logical posting payload as the original comparison. These counts exclude the shared table, allocator overhead, padding, capacity and scratch space.

## Result

**The two-key order leads at high reuse on the original selective workload.** At 1,000 reads its amortized median was 17% lower than smallest-slice at 10,000 repeated rows and 28% lower at 50,000, with lower p95 in both. It also led on the checked panel. Adding the predicate order reverses the earlier selective ranking against subject-first alone, consistent with the cost of scanning predicate-only probes. The two experiments ran separately, so these figures do not assign an exact share of the earlier gap to those probes. [Original selective timings](01-selective-layouts.md#selective-mix)

**Smallest-slice leads when the narrowing axis changes.** At 1,000 stress reads its amortized median was 4.7× faster than two keys at 10,000 repeated rows and 3.7× faster at 50,000. In the repeated stress mix, 40% of requests have a place-only query or a place-only leg in a union. On the checked panel the stress mix also exercises start-day-only probes. These are full scans for the two-key reader. The scan had the lowest p50 and p95 at one read for every panel and mix.

At 50,000 rows, two keys used 2,800,000 logical bytes versus 3,125,000 for smallest-slice. The relative speedups apply to the scripted mixes and warm fixture, with no observed frequency for these kinds of bounds in a real workload. Larger tables repeat undated templates, and verification and physical memory remain separate. The measured selection costs support retaining the scan for one-off cuts and testing the two-key order on subject/predicate workloads with high reuse. Smallest-slice earns a further comparison when the workload regularly narrows on place or start day. Adoption still depends on the full verified path.

## Measurements

Extra logical bytes.

| Panel | Scan | Smallest-slice | Two keys |
| --- | --- | --- | --- |
| 99 checked | 0 | 7,172 | 5,544 |
| 10,000 repeated | 0 | 625,000 | 560,000 |
| 50,000 repeated | 0 | 3,125,000 | 2,800,000 |

Ordered offsets per probe, identical across the readers.

| Panel | Mix | Min | Mean, rounded down | Max |
| --- | --- | --- | --- | --- |
| 99 checked | selective | 0 | 2 | 9 |
| 99 checked | stress | 1 | 4 | 11 |
| 10,000 repeated | selective | 0 | 172 | 970 |
| 10,000 repeated | stress | 31 | 356 | 970 |
| 50,000 repeated | selective | 0 | 861 | 4,853 |
| 50,000 repeated | stress | 157 | 1,783 | 4,853 |

Amortized p50 / p95 in µs per read, including one build per cut.

| Panel | Mix | Reads | Scan | Smallest-slice | Two keys |
| --- | --- | --- | --- | --- | --- |
| 99 checked | selective | 1 | 1.800 / 4.800 | 16.100 / 26.200 | 8.900 / 31.200 |
| 99 checked | selective | 1,000 | 1.113 / 1.461 | 0.292 / 0.474 | 0.244 / 0.386 |
| 99 checked | stress | 1 | 1.400 / 5.000 | 14.700 / 18.500 | 8.200 / 10.400 |
| 99 checked | stress | 1,000 | 1.196 / 2.137 | 0.340 / 0.408 | 0.603 / 0.780 |
| 10,000 repeated | selective | 1 | 123.900 / 392.000 | 1,689.000 / 2,460.200 | 1,287.200 / 1,625.000 |
| 10,000 repeated | selective | 1,000 | 137.339 / 178.352 | 6.272 / 9.328 | 5.179 / 8.592 |
| 10,000 repeated | stress | 1 | 128.600 / 407.000 | 1,716.400 / 2,508.600 | 1,263.900 / 1,982.200 |
| 10,000 repeated | stress | 1,000 | 180.729 / 199.113 | 11.695 / 15.211 | 55.305 / 70.620 |
| 50,000 repeated | selective | 1 | 835.800 / 2,707.200 | 10,112.300 / 12,874.800 | 7,837.500 / 9,497.800 |
| 50,000 repeated | selective | 1,000 | 802.691 / 965.016 | 40.350 / 51.138 | 28.949 / 39.897 |
| 50,000 repeated | stress | 1 | 892.900 / 2,604.900 | 9,755.300 / 11,419.600 | 8,321.300 / 10,360.800 |
| 50,000 repeated | stress | 1,000 | 1,630.556 / 1,866.992 | 139.330 / 274.485 | 512.571 / 709.411 |

Build p50 / p95 in µs per cut and lookup p50 / p95 in µs per read, from the 1,000-read cells.

| Panel | Mix | Scan lookup | Smallest-slice build | Smallest-slice lookup | Two-key build | Two-key lookup |
| --- | --- | --- | --- | --- | --- | --- |
| 99 checked | selective | 1.113 / 1.461 | 12.300 / 18.600 | 0.280 / 0.457 | 6.300 / 13.500 | 0.238 / 0.378 |
| 99 checked | stress | 1.196 / 2.137 | 11.700 / 27.700 | 0.326 / 0.399 | 6.100 / 10.100 | 0.598 / 0.774 |
| 10,000 repeated | selective | 137.339 / 178.352 | 1,756.700 / 2,736.300 | 4.519 / 7.410 | 1,260.600 / 1,556.200 | 3.897 / 7.104 |
| 10,000 repeated | stress | 180.729 / 199.113 | 1,770.100 / 2,076.100 | 9.914 / 12.997 | 1,277.500 / 1,591.600 | 53.989 / 69.250 |
| 50,000 repeated | selective | 802.691 / 965.016 | 9,977.400 / 11,295.700 | 30.502 / 40.145 | 7,901.700 / 11,908.900 | 21.156 / 31.685 |
| 50,000 repeated | stress | 1,630.556 / 1,866.992 | 15,601.600 / 26,886.200 | 125.022 / 247.599 | 12,297.000 / 20,775.900 | 487.250 / 689.990 |

## Reproduce

```powershell
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --offline --test selective_layouts
cargo test --release --manifest-path spikes/lasting-facts/Cargo.toml --locked --offline --test selective_layouts measure_two_key_ablation -- --ignored --nocapture --test-threads=1
cargo clippy --manifest-path spikes/lasting-facts/Cargo.toml --locked --offline --test selective_layouts -- -D warnings
```

The default `two_keys::two_key_order_matches_scan_in_checked_and_repeated_panels` checks the fresh panel and 200 repeated offsets. The opt-in `two_keys::measure_two_key_ablation` checked ordered parity on the exact timed probes and emitted all 36 comparisons in 85.98 seconds.
