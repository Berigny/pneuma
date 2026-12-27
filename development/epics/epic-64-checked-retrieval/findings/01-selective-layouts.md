# E64-T01 · When a smaller posting slice pays

## Readers and inputs

The scan (`Rows::filter`), original four axes, smallest-slice four axes, original place-first columns and a subject-first sorted layout all saw the same immutable rows and typed queries. The smallest-slice lookup bounds every requested posting, takes the shortest by entry count and checks the other bounds against those rows. It sorts and deduplicates the survivors. Like the original, it evaluates each region before the ordered union. The subject-first layout sorts `(subject, predicate, offset)`, bounds the subject interval and also bounds the predicate when the subject is exact. It reads the remaining conditions from the common rows and falls back to the scan when no subject narrows the order. [Candidate](../../../../spikes/lasting-facts/src/axes.rs) · [comparison and probes](../../../../spikes/lasting-facts/tests/selective_layouts.rs)

The checked panel captures fresh, scripted hook replies in a throwaway vault. `Snapshot::on(10)` yielded 99 rows, of which 64 have a start day. One joint claim cites two checked replies under different open primary places. The separate scaling fixture repeats 241 undated, checked templates in manufactured proportions to reach 100, 1,000, 10,000 and 50,000 offsets. It duplicates one joint template on 5% of offsets, one subject on 20%, and spreads the others over the catalog. These multiplicities give no additional facts or corroboration. Missing positions are also tested on an actual fold before the source's default place claim.

Each mix cycles through 20 probes. The selective mix has 60% exact subject and hot predicate, 10% exact subject alone, 10% rarer predicate alone, 10% absent subject, and 10% unions that overlap at the joint claim. The broad mix has 50% hot predicate alone, 20% the full predicate interval, 15% a place prefix, 10% unrestricted, and 5% an overlapping union over predicate ranges. In the checked panel one of the three broad place probes uses a start-day interval instead. Every layout had to match the scan's ordered offsets before a timing cell ran. The default tests additionally cover all 16 axis subsets on every checked row, multi-axis intervals, empty unions, absent dates and places, and a union containing an unrestricted region.

## How the costs were measured

One release run in the checkout based on f356e28 used Windows 11, Intel Xeon Platinum 8370C, four exposed cores, and Rust 1.100.1. The harness used one test thread. Each cell has 20 samples, with every reader in each run position four times. For each sample, build one layout, then run 1, 10, 100 or 1,000 reads over the same cut. Rotate the starting probe by seven on each sample. The lookup interval includes allocation, materialization, ordering and disposal of results. The common rows and query stream are prepared before the timers. Source verification, vault reads, resolution, question placement and response assembly are outside these costs.

Percentiles are nearest-rank across samples. Lookup and amortized times are per read, computed from each sample's complete batch. At 1,000 reads the p95 is over batch averages. At one read each sample measures a single query. Amortized time charges the observed build and query batch together before dividing by reuse count. The scan needs no extra build. The common row table is warmed by parity checks. Machine background activity was uncontrolled, so small differences need a rerun on the representative verified path.

Payload is the same fixed-width logical field accounting as E59, excluding common rows, allocation overhead, capacity, padding and scratch space. The shared axes layout charges position plus offset for each posting. Place-first columns charge 55 bytes per place tuple or unplaced sentinel. The subject order charges 44 bytes per row for subject (32), predicate (4) and offset (8). The scan needs no auxiliary table. [E59 payload definition](../../epic-59-order-and-fact-axes/findings/07-layout-method.md)

## Further comparisons

The [two-key comparison](01-two-keys.md) changes the selective ranking. It adds a predicate order to the subject order and wins that mix at high reuse. The four-axis reader leads on a stress mix using place-only lookups. The [checked projection](01-checked-cost.md) finds the shared work much larger than the differences between layouts on a small cut. Keep the following results as the comparison with a single sort.

## Decision

**Keep the plain checked reference. Carry the smallest-slice reader forward only as a candidate for highly reused cuts.** At one read per cut the scan had the lowest median and p95 in every cell. The subject order had the lowest selective median at 10 reads across all five panels and usually at 100. At 50,000 repeated rows the smallest-slice selective median first led at 100 reads, by 133.165 versus 139.007 µs. At 1,000 reads it led the subject order by 38.739 versus 79.188 µs per read, with p95 of 84.859 versus 149.695 µs. Its logical payload was 3,125,000 versus 2,200,000 bytes, about 42% more. In the 1,000- and 10,000-row selective panels the first tested median win over the subject order was at 1,000 reads.

The scan led the broad median at 10 reads in every panel. At 1,000 broad reads the smallest-slice median led in all five panels, with a smaller edge at 10,000 and 50,000 rows. In those two panels the subject order had the lower p95. In the fresh 99-row selective panel at 1,000 reads the smallest-slice median was 0.526 versus 0.553 µs for the subject order, with p95 of 0.627 versus 0.617 µs. The original axes and place-first columns finished behind at least one alternative on amortized median in every cell.

These timings compare selection under two scripted mixes. The large panels reuse a small set of undated templates and the same probe cycle. The timed path pays for complete ordered output and uses warm common rows. Workload frequency, latency with source rechecks, larger diverse histories and physical memory usage remain open. A representative end-to-end win after rebuilding and rechecking, with an acceptable space cost, is the gate for adoption. [E64 decision rule](SYNTHESIS.md) · [E59 comparison](../../epic-59-order-and-fact-axes/findings/07-axes-measure.md)

## Local measurements

Returned offsets per probe, identical across readers.

| Panel | Mix | Min | Mean, rounded down | Max |
| --- | --- | --- | --- | --- |
| 99 checked | selective | 0 | 2 | 9 |
| 99 checked | broad | 64 | 89 | 99 |
| 100 repeated | selective | 0 | 2 | 8 |
| 100 repeated | broad | 88 | 94 | 100 |
| 1,000 repeated | selective | 0 | 17 | 97 |
| 1,000 repeated | broad | 855 | 927 | 1,000 |
| 10,000 repeated | selective | 0 | 172 | 970 |
| 10,000 repeated | broad | 8,558 | 9,279 | 10,000 |
| 50,000 repeated | selective | 0 | 861 | 4,853 |
| 50,000 repeated | broad | 42,794 | 46,397 | 50,000 |

Extra logical bytes.

| Panel | Scan | Original and smallest axes, each | Place-first columns | Subject-first |
| --- | --- | --- | --- | --- |
| 99 checked | 0 | 7,172 | 5,500 | 4,356 |
| 100 repeated | 0 | 6,250 | 5,775 | 4,400 |
| 1,000 repeated | 0 | 62,500 | 57,750 | 44,000 |
| 10,000 repeated | 0 | 625,000 | 577,500 | 440,000 |
| 50,000 repeated | 0 | 3,125,000 | 2,887,500 | 2,200,000 |

Build p50 / p95 in µs per cut from the selective arm with 1,000 reads. Both axes readers call the same builder. The run measures separate build samples for each.

| Panel | Original axes | Smallest-slice axes | Place-first columns | Subject-first |
| --- | --- | --- | --- | --- |
| 99 checked | 24.000 / 28.400 | 26.100 / 74.500 | 17.900 / 42.600 | 9.200 / 12.000 |
| 100 repeated | 16.400 / 26.000 | 15.400 / 27.400 | 16.800 / 24.000 | 6.700 / 11.900 |
| 1,000 repeated | 135.600 / 201.300 | 140.200 / 216.900 | 122.000 / 184.100 | 77.100 / 113.800 |
| 10,000 repeated | 1,673.900 / 2,446.500 | 2,160.600 / 4,343.300 | 1,784.600 / 3,194.200 | 986.500 / 1,627.300 |
| 50,000 repeated | 10,799.700 / 20,440.600 | 10,436.600 / 18,664.400 | 11,229.600 / 20,457.900 | 6,095.300 / 13,338.800 |

Lookup p50 / p95 in µs per read at 1,000 reads per cut, excluding build.

| Panel | Mix | Scan | Original axes | Smallest-slice axes | Place-first columns | Subject-first |
| --- | --- | --- | --- | --- | --- | --- |
| 99 checked | selective | 1.777 / 2.140 | 3.030 / 3.547 | 0.493 / 0.601 | 1.864 / 2.218 | 0.544 / 0.608 |
| 99 checked | broad | 2.323 / 4.174 | 2.754 / 5.445 | 1.993 / 3.237 | 3.629 / 4.832 | 2.704 / 3.294 |
| 100 repeated | selective | 1.226 / 1.887 | 2.444 / 3.674 | 0.402 / 0.569 | 1.197 / 1.956 | 0.366 / 0.608 |
| 100 repeated | broad | 1.506 / 2.135 | 2.009 / 2.942 | 1.187 / 1.638 | 2.063 / 3.178 | 1.513 / 2.051 |
| 1,000 repeated | selective | 13.286 / 16.831 | 15.517 / 22.336 | 0.919 / 1.341 | 10.086 / 13.942 | 1.337 / 2.213 |
| 1,000 repeated | broad | 10.076 / 12.880 | 14.029 / 17.785 | 8.188 / 9.731 | 18.989 / 26.516 | 10.163 / 13.075 |
| 10,000 repeated | selective | 136.079 / 350.712 | 156.097 / 371.658 | 4.570 / 10.615 | 94.496 / 227.385 | 11.124 / 25.658 |
| 10,000 repeated | broad | 125.725 / 190.711 | 133.994 / 193.485 | 119.317 / 177.215 | 231.414 / 297.858 | 130.237 / 160.576 |
| 50,000 repeated | selective | 827.408 / 1,526.644 | 844.733 / 1,626.557 | 27.700 / 65.081 | 461.664 / 941.503 | 73.210 / 138.497 |
| 50,000 repeated | broad | 755.611 / 1,147.180 | 745.745 / 1,046.805 | 696.758 / 1,044.315 | 1,314.425 / 1,846.766 | 782.647 / 997.490 |

Amortized p50 / p95 in µs per read, including one observed build per cut.

### Selective mix

| Panel | Reads | Scan | Original axes | Smallest-slice axes | Place-first columns | Subject-first |
| --- | --- | --- | --- | --- | --- | --- |
| 99 checked | 1 | 1.800 / 6.300 | 18.200 / 47.100 | 15.700 / 99.600 | 13.000 / 78.600 | 7.100 / 21.500 |
| 99 checked | 10 | 1.970 / 2.230 | 4.870 / 5.200 | 2.200 / 2.310 | 2.980 / 3.570 | 1.270 / 1.440 |
| 99 checked | 100 | 1.627 / 2.293 | 3.056 / 4.408 | 0.599 / 1.259 | 1.731 / 2.452 | 0.508 / 0.838 |
| 99 checked | 1,000 | 1.777 / 2.140 | 3.057 / 3.577 | 0.526 / 0.627 | 1.894 / 2.234 | 0.553 / 0.617 |
| 100 repeated | 1 | 1.800 / 6.900 | 19.900 / 51.300 | 16.000 / 53.000 | 13.800 / 28.100 | 8.500 / 10.400 |
| 100 repeated | 10 | 2.180 / 6.250 | 6.950 / 21.670 | 2.520 / 6.410 | 3.290 / 10.420 | 1.540 / 7.200 |
| 100 repeated | 100 | 1.816 / 2.187 | 4.023 / 5.026 | 0.740 / 0.800 | 2.028 / 2.369 | 0.654 / 0.967 |
| 100 repeated | 1,000 | 1.226 / 1.887 | 2.463 / 3.701 | 0.420 / 0.602 | 1.208 / 1.974 | 0.373 / 0.621 |
| 1,000 repeated | 1 | 12.200 / 51.700 | 148.600 / 228.000 | 103.000 / 197.300 | 131.600 / 167.500 | 85.400 / 113.000 |
| 1,000 repeated | 10 | 13.730 / 16.240 | 31.950 / 38.420 | 12.800 / 16.250 | 22.010 / 25.210 | 9.530 / 12.130 |
| 1,000 repeated | 100 | 13.542 / 17.477 | 17.836 / 23.168 | 2.391 / 3.832 | 11.360 / 19.053 | 2.223 / 3.447 |
| 1,000 repeated | 1,000 | 13.286 / 16.831 | 15.661 / 22.538 | 1.065 / 1.559 | 10.201 / 14.126 | 1.408 / 2.327 |
| 10,000 repeated | 1 | 119.100 / 405.400 | 1,574.300 / 2,226.300 | 1,453.400 / 1,907.800 | 1,617.500 / 1,798.300 | 899.400 / 1,004.200 |
| 10,000 repeated | 10 | 139.350 / 236.970 | 321.570 / 458.030 | 161.670 / 298.420 | 264.110 / 293.650 | 109.370 / 168.010 |
| 10,000 repeated | 100 | 128.400 / 215.806 | 178.657 / 269.949 | 26.093 / 52.130 | 106.355 / 181.896 | 21.464 / 38.724 |
| 10,000 repeated | 1,000 | 136.079 / 350.712 | 157.689 / 373.779 | 6.882 / 14.060 | 96.170 / 230.051 | 12.095 / 27.284 |
| 50,000 repeated | 1 | 1,128.800 / 3,391.300 | 10,715.600 / 13,848.900 | 10,229.900 / 11,581.000 | 11,304.000 / 12,692.100 | 5,960.700 / 7,500.400 |
| 50,000 repeated | 10 | 939.200 / 2,171.640 | 1,954.620 / 4,281.550 | 1,175.540 / 2,810.150 | 1,583.220 / 3,938.260 | 747.710 / 1,914.630 |
| 50,000 repeated | 100 | 798.291 / 1,067.291 | 940.725 / 1,199.226 | 133.165 / 175.869 | 571.762 / 728.235 | 139.007 / 179.405 |
| 50,000 repeated | 1,000 | 827.408 / 1,526.644 | 856.465 / 1,651.341 | 38.739 / 84.859 | 472.428 / 967.935 | 79.188 / 149.695 |

### Broad mix

| Panel | Reads | Scan | Original axes | Smallest-slice axes | Place-first columns | Subject-first |
| --- | --- | --- | --- | --- | --- | --- |
| 99 checked | 1 | 2.400 / 6.200 | 21.700 / 64.200 | 20.800 / 59.200 | 18.400 / 47.000 | 10.200 / 38.700 |
| 99 checked | 10 | 1.540 / 3.020 | 2.550 / 7.560 | 2.160 / 8.430 | 2.810 / 4.880 | 1.910 / 3.250 |
| 99 checked | 100 | 1.846 / 2.833 | 1.737 / 3.157 | 1.388 / 2.304 | 2.288 / 3.958 | 1.599 / 2.737 |
| 99 checked | 1,000 | 2.323 / 4.174 | 2.799 / 5.491 | 2.019 / 3.288 | 3.648 / 4.853 | 2.714 / 3.304 |
| 100 repeated | 1 | 2.400 / 4.400 | 20.400 / 50.100 | 17.000 / 62.800 | 15.700 / 57.800 | 10.100 / 16.600 |
| 100 repeated | 10 | 2.070 / 5.260 | 4.670 / 7.500 | 3.330 / 5.810 | 4.600 / 5.400 | 3.180 / 5.020 |
| 100 repeated | 100 | 1.382 / 2.035 | 2.177 / 3.290 | 1.409 / 1.882 | 2.245 / 3.053 | 1.436 / 1.658 |
| 100 repeated | 1,000 | 1.506 / 2.135 | 2.022 / 2.958 | 1.199 / 1.653 | 2.074 / 3.199 | 1.519 / 2.059 |
| 1,000 repeated | 1 | 8.700 / 13.900 | 109.800 / 161.300 | 100.400 / 146.100 | 109.000 / 154.200 | 70.100 / 91.100 |
| 1,000 repeated | 10 | 10.960 / 17.440 | 23.550 / 29.570 | 18.280 / 23.310 | 29.640 / 32.980 | 17.540 / 19.870 |
| 1,000 repeated | 100 | 9.966 / 12.617 | 14.652 / 22.169 | 9.230 / 13.188 | 19.569 / 21.637 | 10.710 / 15.762 |
| 1,000 repeated | 1,000 | 10.076 / 12.880 | 14.169 / 18.010 | 8.325 / 9.909 | 19.102 / 26.633 | 10.241 / 13.157 |
| 10,000 repeated | 1 | 108.200 / 283.100 | 1,669.700 / 2,149.000 | 1,550.400 / 1,920.500 | 1,799.500 / 2,584.800 | 1,023.600 / 1,331.000 |
| 10,000 repeated | 10 | 142.660 / 193.270 | 294.230 / 488.500 | 309.470 / 475.830 | 419.210 / 580.490 | 241.590 / 386.370 |
| 10,000 repeated | 100 | 121.986 / 166.575 | 148.012 / 192.786 | 132.443 / 167.323 | 237.157 / 313.234 | 133.479 / 204.645 |
| 10,000 repeated | 1,000 | 125.725 / 190.711 | 135.745 / 196.000 | 121.537 / 178.828 | 233.558 / 300.175 | 131.215 / 161.516 |
| 50,000 repeated | 1 | 959.900 / 2,409.200 | 11,033.800 / 12,713.000 | 11,895.100 / 16,907.500 | 12,316.500 / 17,401.400 | 7,165.700 / 10,130.200 |
| 50,000 repeated | 10 | 1,073.340 / 4,285.620 | 1,880.430 / 5,943.170 | 2,018.770 / 5,535.340 | 2,692.970 / 7,266.890 | 1,740.320 / 5,308.740 |
| 50,000 repeated | 100 | 849.805 / 2,047.490 | 942.540 / 1,185.831 | 963.988 / 1,342.042 | 1,549.610 / 2,314.242 | 941.527 / 1,287.853 |
| 50,000 repeated | 1,000 | 755.611 / 1,147.180 | 755.548 / 1,057.113 | 708.049 / 1,054.400 | 1,325.013 / 1,860.535 | 788.958 / 1,007.136 |

## Reproduce

Run from the repository root with the pinned toolchain. The timing test emits build, lookup and amortized p50 and p95 for every cell in nanoseconds, along with the logical bytes and query result counts. The local release timing completed all 200 layout and workload combinations in 208.59 seconds.

```powershell
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --offline --test selective_layouts --test axes --test layouts
cargo test --release --manifest-path spikes/lasting-facts/Cargo.toml --locked --offline --test selective_layouts measure_lookup_crossover -- --ignored --nocapture --test-threads=1
cargo clippy --manifest-path spikes/lasting-facts/Cargo.toml --locked --offline --test selective_layouts -- -D warnings
```

Default cases `checked_rows_match_on_every_axis_and_overlapping_regions` and `missing_place_and_day_do_not_match_bounds` assert parity and contain no timing bounds. `measure_lookup_crossover` is ignored by default.
