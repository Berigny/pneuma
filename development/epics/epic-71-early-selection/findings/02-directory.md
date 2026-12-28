# E71-T02 · Route prompt IDs from receipts

`Directory(rows)` snapshots ordered triples of prompt ID, reply ID and field or `None`. `select(wanted, receipts, separate)` compares every pair in the complete authoritative cut before calling the supplied predicate. A malformed, missing, extra, reordered or replaced receipt raises `ValueError`. `append(prompt_id, reply_id, field_or_None)` makes a fresh snapshot and rejects ID reuse in either column.

Selection keeps all unclassified rows and exact requested fields. For other fields, it excludes a row only when the predicate returns literal `True` for every requested reading. It checks each distinct field pair once per read. With no readings it keeps all prompts in input order. Only prompt IDs are returned. Predicate failures abort the read, and the next read checks the pairs again.

The caller supplies `None` for unavailable or unclassified rows and for questions, cautions, possible corrections and other rows that lack an eligible exclusion field. Matching receipt IDs establish the same ordered identifiers. The caller must rebuild when field eligibility changes under the same IDs. The directory carries no source bodies, values or answer decisions. Body availability and source authority are checked at the next boundary. [Protocol](../../../../spikes/blind-recall/early-selection.md)

## Local measurement

Python 3.13.11 on Windows, with 10,000 synthetic triples and seven distinct classified fields. Exact ordered parity held for one reading, two readings and no reading. The arms retained 5,000, 7,500 and 10,000 prompt IDs respectively. Both arms validate the full receipt cut and check distinct field pairs once. The direct arm stores validated rows without a field directory and classifies exclusions during its scan.

| Median elapsed ms, nine samples | Direct | Directory |
|---|---:|---:|
| Build from 10,000 rows | 253.835 | 242.458 |
| Append one pair to the same original cut | 1.144 | 1.069 |
| 12 selections on one unchanged cut | 958.093 | 838.463 |

Each selection batch performs four of each reading profile, with arm order alternated. Times include receipt validation and result tuple assembly. Append copies the immutable sequence and ID set. Every lookup still checks all receipts. This single local fixture measures metadata work, with no body opens, parser, rule engine, vault latency or answer production in the timing.

## Reproduce

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_routing.py' -v
python3 -I -B -c "import sys; sys.path.insert(0, 'spikes/blind-recall'); import test_routing; test_routing.benchmark()"
```

All ten focused cases passed. They cover complete cut validation, cross-column uniqueness, preserved unknowns and exact fields, multiple readings, immutable append, rebuilt eligibility, fresh callback results after failure and ordered parity. The benchmark runs separately from unit test discovery.
