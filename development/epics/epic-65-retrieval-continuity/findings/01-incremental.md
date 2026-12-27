# E65-T01 · Incremental postings at verified cuts

See [verified parsing reuse](01-parsing.md) for a separate test of reducing the common work measured here.

## Compared readers

The scan, the rebuilt two-key order, the rebuilt four axes using the shortest slice, and the incremental postings all read the same newly checked rows. The two-key control uses the existing subject order and a predicate order for queries without a subject. Each region intersects its bounds before the union. The incremental reader keeps sorted vectors of postings addressed by recyclable slots, plus a directory of current claim IDs and coordinates. A merge of the directory and the new claim-ID-ordered table discovers edits and binds slots to current offsets. The merge runs even when no posting changes. A place move edits just the affected place postings. Replacement of a source can retire one claim ID and add another while its coordinates and value stay the same. The query’s result holds references to the current table. Only layout metadata crosses cuts. [Experiment](../../../../spikes/lasting-facts/tests/selective_layouts/incremental.rs)

At every exercised cut, the source reader checks the vault and exact index against the current fold. The experiment uses one client and project, hook replies, the existing dated grammar and resolution for day 10, and the fold’s recall eligibility at its head period. Scope, eligibility, withdrawal, taint and erasure constrain the input. At the restored dissent, an independent read of all in-scope sources confirms that both eligible records reach the existing resolver and neither value is selected. The dated correction has a later start day. Every returned row carries the original current citations, and a fresh vault recheck covers each distinct cited record per query. The experiment keeps this source and resolution policy fixed for all layouts.

The captured traces include append, an out-of-project contrary statement, an ordinary recall use, a verified retry of its exact record, a new use advancing the head with unchanged indexed keys, a place move, a second source of the same value followed by withdrawal of the first, a withdrawal and restore of one source of a two-source claim, newly eligible dissent, dated correction, taint, erasure and aging. Replay folds the current log from scratch and rebuilds the exact index and the posting lists. The test compares replay with the last live result after erasure, using surviving evidence. The experiment uses no persisted link to a retired claim. It covers completed capture/action cuts and a compound step that captures a dissent and withdraws it before reading.

## Release method

Both panels use four groups of 24 scripted claims plus anchors undergoing the same transitions. The diverse groups vary their subjects across captures. The repeated groups capture separate occurrences of the same 24 topics, including dates, with distinct source records. The repeated claims provide load and no measure of independent corroboration. One mix uses a ten-probe cycle of selective, rare-predicate, overlapping-union and missing-subject queries. The other cycles through rare and dominant places, place–predicate bounds, start-day bounds, overlapping unions, bounds with no matches and an empty union.

The two mixes use the E64 counts of 380, 73, 65, 59, 17, 18, 17, 13, 3 and 1 groups of one through ten reads, totaling 646 groups and 1,410 reads. Each round measures one ten-probe sequence per mix at each cut and weights the observed query-time prefixes by those counts. It charges one preparation and index refresh or build per group. A verified duplicate is checked separately at its same head and belongs to the unchanged group. The weighted totals include both cold loads, startup and replay. The event frequencies in the fixture are scripted. Only the reuse weights come from E64. [E64 measured reuse distribution](../../epic-64-checked-retrieval/findings/99-finalise.md#weighting-by-the-observed-reuse-counts)

One Windows 11 release run used Rust 1.100.1 and one test thread. The four arms rotate across cuts and rounds. The p50 and p95 are nearest rank across eight weighted means per panel and mix, so p95 is the largest sample. **Hot** is lookup alone, including ordered offsets. **Layout** adds discovery and posting edits or a full build. **Checked** additionally charges the fresh scoped source read, valid-time resolution and selected-citation rechecks. The benchmark measures those common operations once at each cut and charges the same observed costs to all arms after verifying ordered parity. Capture, fold catch-up, log replay itself, question production, serialization and layout disposal outside replay are excluded. Rechecks use the same immutable cut. Scope switches, clock-only expiry and changes to blob availability without a logged head change need separate study.

Logical payload uses E64’s field widths. In addition to the four posting lists, the incremental count charges every current claim ID, slot and coordinate in the directory, the offset binding including vacant slots, the vacancy list and the slot count. Payload excludes the shared table, transient change lists, padding, allocator overhead and capacity.

## Result

**Keep the scan for this reuse distribution.** Incremental hot lookup had a lower median than scan in all four panel and mix combinations. Once the merge and posting work were charged, incremental medians were 12.215–13.544 µs per read versus 1.924–2.324 µs for scan, 6.510–8.773 µs for the two-key rebuild and 11.755–12.602 µs for the four-axis rebuild. The merge alone cost 5.745–6.117 µs per read. Incremental peak logical payload was 21,761 bytes, about 2.9 times rebuilt axes. The checked medians clustered around 36–37 ms per read across the readers. Source reconstruction and checking dominated the difference in layouts.

The logs confirmed 16 distinct live heads plus the cold replay. Each round exercised 18 checkpoints including the duplicate, with 17 charged cuts. Zero edits at the new use still required a fresh read, and the duplicate independently rechecked the unchanged snapshot. In the first round both made 231 fresh vault checks on each panel. Restoring the dissent retired the old current row because both sources were considered and the resolver withheld. Preserving the value during a support replacement preserved no right to serve the withdrawn citation.

This is one in-memory design over at most 105 live rows. The full read remains necessary in this experiment. The metadata merge by itself cannot identify all records affected by a state change. A larger or more stable workload, a different retirement pattern, cache invalidation from logged dependencies, physical memory and production timing remain open. [E64 checked projection](../../epic-64-checked-retrieval/findings/01-checked-cost.md)

## Observed changes

The two panels gave the same counts below. A change to the slot-to-offset binding may occur at any cut. The table counts actual edits to the four posting vectors.

| Cut | Head | Rows | Added | Retired | Moved | Posting edits | Fresh vault checks |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Startup | 109 | 103 | 103 | 0 | 0 | 375 | 226 |
| Append | 119 | 104 | 1 | 0 | 0 | 4 | 231 |
| Out of scope | 129 | 104 | 0 | 0 | 0 | 0 | 231 |
| New use | 130 | 104 | 0 | 0 | 0 | 0 | 231 |
| Verified duplicate | 130 | 104 | 0 | 0 | 0 | 0 | 231 |
| Another new use | 131 | 104 | 0 | 0 | 0 | 0 | 231 |
| Place move | 132 | 104 | 0 | 0 | 1 | 2 | 231 |
| Second source | 143 | 105 | 1 | 0 | 0 | 3 | 234 |
| First source withdrawn | 144 | 104 | 0 | 1 | 0 | 3 | 231 |
| Pair source withdrawn | 145 | 102 | 0 | 2 | 0 | 7 | 227 |
| Pair source restored | 146 | 104 | 2 | 0 | 0 | 7 | 231 |
| Dissent captured and withdrawn | 157 | 104 | 0 | 0 | 0 | 0 | 231 |
| Dissent restored | 158 | 103 | 0 | 1 | 0 | 4 | 236 |
| Dated correction | 168 | 104 | 1 | 0 | 0 | 4 | 241 |
| Taint | 169 | 103 | 0 | 1 | 0 | 3 | 238 |
| Erasure | 170 | 102 | 0 | 1 | 0 | 3 | 235 |
| Age by 40 periods | 180 | 1 | 1 | 102 | 0 | 376 | 3 |
| Replay with a cold index | 180 | 1 | 1 | 0 | 0 | 3 | 3 |

## Measurements

Peak auxiliary logical bytes.

| Panel | Scan | Incremental | Two keys | Rebuilt axes |
| --- | --- | --- | --- | --- |
| diverse | 0 | 21,761 | 5,880 | 7,576 |
| repeated | 0 | 21,761 | 5,880 | 7,576 |

Discovery and index work in p50 / p95 µs per read, weighted by the E64 counts. The incremental column includes startup, retirement and replay reset.

| Panel | Incremental discovery | Incremental posting work | Two-key build | Four-axis build |
| --- | --- | --- | --- | --- |
| diverse | 5.745 / 8.804 | 5.346 / 7.885 | 5.611 / 10.483 | 10.486 / 30.653 |
| repeated | 6.117 / 8.448 | 5.222 / 7.850 | 6.883 / 11.798 | 11.197 / 16.065 |

Common checked work in p50 / p95 ms per read.

| Panel | Mix | Fresh source read | Citation rechecks |
| --- | --- | --- | --- |
| diverse | selective | 36.623 / 51.175 | 0.406 / 0.581 |
| diverse | place | 36.623 / 51.175 | 0.691 / 1.108 |
| repeated | selective | 35.329 / 54.395 | 0.545 / 0.740 |
| repeated | place | 35.329 / 54.395 | 0.823 / 1.093 |
Total p50 / p95 per read. Stage medians are taken separately.

| Panel | Mix | Reader | Hot µs | Layout µs | Checked ms |
| --- | --- | --- | --- | --- | --- |
| diverse | selective | Scan | 2.202 / 3.092 | 2.202 / 3.092 | 36.941 / 51.759 |
| diverse | selective | Incremental | 1.300 / 2.006 | 12.215 / 18.343 | 36.951 / 51.770 |
| diverse | selective | Two keys | 0.921 / 1.103 | 6.510 / 11.587 | 36.946 / 51.766 |
| diverse | selective | Rebuilt axes | 1.306 / 2.501 | 11.793 / 32.318 | 36.951 / 51.770 |
| diverse | place | Scan | 1.924 / 4.536 | 1.924 / 4.536 | 37.316 / 52.283 |
| diverse | place | Incremental | 1.376 / 3.812 | 12.318 / 20.149 | 37.327 / 52.293 |
| diverse | place | Two keys | 1.782 / 2.952 | 7.336 / 13.436 | 37.322 / 52.291 |
| diverse | place | Rebuilt axes | 1.092 / 2.206 | 11.755 / 32.859 | 37.326 / 52.293 |
| repeated | selective | Scan | 2.324 / 3.237 | 2.324 / 3.237 | 35.861 / 55.130 |
| repeated | selective | Incremental | 1.377 / 1.533 | 13.544 / 15.345 | 35.874 / 55.142 |
| repeated | selective | Two keys | 0.968 / 1.570 | 7.895 / 13.369 | 35.866 / 55.135 |
| repeated | selective | Rebuilt axes | 1.404 / 2.195 | 12.602 / 17.716 | 35.871 / 55.142 |
| repeated | place | Scan | 2.086 / 2.848 | 2.086 / 2.848 | 36.424 / 55.221 |
| repeated | place | Incremental | 1.445 / 1.730 | 13.483 / 15.532 | 36.437 / 55.234 |
| repeated | place | Two keys | 1.890 / 3.712 | 8.773 / 15.511 | 36.430 / 55.228 |
| repeated | place | Rebuilt axes | 1.165 / 1.438 | 12.363 / 17.316 | 36.433 / 55.233 |

## Reproduce

```powershell
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --offline --test selective_layouts
cargo test --release --manifest-path spikes/lasting-facts/Cargo.toml --locked --offline --test selective_layouts measure_incremental_cuts -- --ignored --nocapture --test-threads=1
cargo clippy --manifest-path spikes/lasting-facts/Cargo.toml --locked --offline --test selective_layouts -- -D warnings
```

The default `incremental::incremental_cuts_match_fresh_ordered_evidence_and_replay` compares offsets, full claims and citations after independent checks. The `incremental::measure_incremental_cuts` timing emits per-cut counts and phase costs. The local release test completed in 37.68 seconds.
