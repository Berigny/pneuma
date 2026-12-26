# Finding 07 · Layout comparison method

At each log cut, project the original checked E59-T09 facts with `Rows::from_checked(state, key, list, facts)`. Supply `Accepted` values from the existing witness reader at that cut, in `Held` order. Each row is undated and every result offset refers to its input position, including repeated facts. The projection checks the recorded head, list version and citation metadata against the fold. The caller supplies the original list and vault-checked facts. The earlier check records a version id, so the harness must retain the immutable list associated with that id. Retain the existing source rechecks when using a result.

Build the dated probe rows separately through `Snapshot::on(day)` after E52-T03 resolves what holds. This table keeps its claim-id order. Use `Predicate::in_list(list, name)` to form predicate bounds on either table. The key is the list revision followed by the zero-based entry, each fitting in a `u16`. Use the same borrowed row table and probes for `Axes`, `Columns`, `Tree` and the `Rows::filter` oracle. Compare returned offsets before scoring. Time row preparation, layout construction and range lookup separately. Keep question placement, source checks and working-set assembly in their respective arms, with scoring keys held outside retrieval.

## Logical payload size

`payload_bytes()` uses fixed field widths across layouts. Place takes 2 bytes, subject 32, predicate 4, start day 8 and row offset 8. Columns and the tree use a 1-byte optional-day tag plus an 8-byte slot for every tuple.

| Layout | Logical bytes |
|---|---|
| Four axes | 10 per distinct place posting, 40 per subject posting, 12 per predicate posting and 16 per explicit start day posting |
| Parallel columns | 55 per tuple, one per distinct place for each row or one with place zero when unplaced |
| One tree | 55 per tuple, with the same place and offset convention as the columns |

The count excludes the common row table, container headers, capacity, padding, tree nodes and their links, temporary allocations during build and query, and allocator overhead. Report it as logical payload. A measurement of heap or resident memory requires separate instrumentation.

## Rust source lines

Count nonblank lines whose trimmed text does not begin with `//`. Count each layout's struct and impl, including its size method, and charge `between` to the four axes. [axes.rs](../../../../spikes/lasting-facts/src/axes.rs)

| Layout | Lines |
|---|---:|
| Four axes including `between` and `Axes::bytes` | 103 |
| Parallel columns | 37 |
| One tree | 32 |

`Axes::bytes` accounts for 31 of the 103 lines and is used for replay comparison. The columns and tree share 22 additional lines in `Tuple`, `tuples`, `matches` and `unique`. Seven lines of field widths are shared across the layouts. The common table, scan, coordinate and query types are outside the counts, as is the separate 10-line `Axes::find_any` impl in [regions.rs](../../../../spikes/lasting-facts/src/regions.rs).

The synthetic fixtures cover row ordering, repeated input facts, absent positions, unplaced facts, mismatched versions, dated day zero and parity with the scan. These checks establish selection and size accounting on the fixtures. Build and query timings and retrieval outcomes belong to the eval runs. [Layout tests](../../../../spikes/lasting-facts/tests/layouts.rs)
