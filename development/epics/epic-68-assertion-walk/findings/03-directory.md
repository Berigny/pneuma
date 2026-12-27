# E68-T03 · Lookup of scoped visits

The directory and direct scan agreed in input order on all 12 queries over 50,000 visits. Both retain applicable ancestor and empty-path cautions. The directory merges exact prefix postings by original row position and keeps each ID's first matching occurrence. Scope, pass start and mark must each match exactly. Siblings and descendants contribute no hits. Invalid keys and malformed rows raise `ValueError`.

The public APIs are `scan(rows, scope, path, start, mark)` and `Directory(rows).lookup(scope, path, start, mark)`. They return tuples of opaque IDs. The directory holds a snapshot of its input. A new read with changed visits needs a new directory. Lookup supplies IDs for the same checks used by the scan.

## Local measurement

Python 3.13.11 on Windows, synthetic seed 6803. The 50,000 rows produced 38,233 distinct keys and 50,000 postings. Seven builds took a median of **142.029 ms**. A separate `tracemalloc` build retained **9,757,052 bytes** and peaked at **14,509,068 bytes** above the already allocated input. These are Python-tracked allocations.

Each profile has six queries. Times are the median of seven batches, divided by six, in microseconds per lookup. Each timed batch was checked for exact parity. Reader order rotated across repetitions. The validated scan assumes the unchanged rows were checked once beforehand and gives a lower-cost direct baseline.

| Profile | Returned IDs per query | Public scan µs | Validated scan µs | Directory µs |
|---|---|---:|---:|---:|
| Selective, including one miss | 14, 19, 12, 15, 15, 0 | 54,865.750 | 3,013.200 | 27.067 |
| Dense, including a sibling query that still finds ancestors | 556, 1,112, 1,668, 2,223, 2,500, 1,390 | 51,886.133 | 3,576.533 | 1,294.517 |

At these medians, charging the entire directory build against an already validated scan gives illustrative break-even points of 48 selective or 63 dense lookups on unchanged rows. Dense requests merge and deduplicate more postings. This trial measures lookup and tuple construction on one deterministic fixture. It leaves memory outside Python, rule evaluation, source verification and full-reader latency unmeasured.

## Reproduce

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_visit_index.py' -v
PNEUMA_VISIT_MEASURE=1 python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_visit_index.py' -v
```

The eight cases test all nine path depths, all 16 valid pass and mark combinations, ordering and duplicate IDs, literal labels, invalid input, snapshot lifetime and exact parity at scale. Both local runs passed. The measurement mode adds seven build samples, a separate allocation run and repeated lookup timings.
