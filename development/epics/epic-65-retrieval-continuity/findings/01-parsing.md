# Rechecking a source without repeating the same work

The [posting trial](01-incremental.md) found that building the eligible claims took much longer than selection. This [additional trial](../../../../spikes/lasting-facts/tests/selective_layouts/reuse.rs) separates two ways of reducing that shared cost.

1. Keep parsed, single-source claims temporarily for one synthetic vault, caller and fixed grammar. Walk the live hook replies again at every cut. Reuse a parse only if the source standing is identical and the current scope, eligibility and vault checks succeed. Rebuild exclusions and resolve the entire set of claims again, including the objections. Discard the temporary table before erasure and replay.
2. During one immutable read, check each source once and share its verification result among all facts in that source. Start with an empty set of checks on the next read, even if the log head has not changed. Never share a check across callers.

All four arms discover the source records from the log. At all 18 cuts the results had to match the full parse, including all claims, source IDs, spans, grades, excluded records, disagreements and the rule engine's complete dated resolution. A separate test simulates failure of verification at the same head, then restoration. Both reuse variants must discard the claim and parse it afresh on return.

## Results

Each trial follows the same series of 18 reads through new records, a duplicate, use events, place moves, replacement, withdrawal, restoration, dissent, correction, taint, erasure, ageing and replay. The base script has short replies. Each extra batch is a single reply with 24 distinct statements, some dated. Each row shows the median and p95 **milliseconds for the whole series** in 12 local release rounds, rotating reader order. With 12 observations the nearest-rank p95 is the largest observed sample.

| Extra batches | Full parse | Reuse parses | Full parse, check once | Reuse parses, check once |
|---:|---:|---:|---:|---:|
| 0 | 162.25 / 204.42 | 54.43 / 66.18 | 90.10 / 114.71 | 43.30 / 49.72 |
| 1 | 423.62 / 598.88 | 101.75 / 134.31 | 178.28 / 269.59 | 66.30 / 99.41 |
| 4 | 1,237.97 / 1,653.04 | 237.24 / 283.06 | 458.21 / 612.14 | 139.70 / 162.84 |

Calls reaching the vault verifier across the 18 reads in the same column order were 427, 173, 117, 117 for the short case. One extra batch gave 1,243, 289, 133, 133. Four gave 3,691, 637, 181, 181. With both changes, the median was 3.75 times faster on short replies and 8.86 times faster on the four-batch script. Against a full parse that already shares the verification result, the gains were 2.08 and 3.28 times respectively.

These measurements include discovering source records, parsing or checking cached material, rebuilding the claim list, resolving the day and clearing the cache before erasure and replay. They exclude log writes, capture, compiling the fixed rules, additional multi-source proposals, constructing the lookup layout, selecting answers, rendering and comparison assertions. The 18 cuts have equal weight here. The [layout trial](01-incremental.md) separately models the original reuse counts. Do not combine the timings or extrapolate the ratios to full assistant speed.

## Adoption questions

An immutable read and single writer are assumptions. A shared result would be unsafe if source contents could change partway through a read. A live implementation also needs an explicit lifetime, a memory limit and invalidation on scope, rule, grammar or key changes and before any erasure. Persisting derived text would create additional obligations. The test stores nothing on disk beyond ordinary throwaway vault operations. Peak memory and larger histories remain unmeasured.

Start with a separate trial of verification once per source **within a proven immutable read**. It needs no cross-read storage of parsed text and cut the four-batch median from 1,237.97 to 458.21 ms. Treat reuse of parses between reads as a distinct decision.

```sh
cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts incremental::reuse::
cargo test --locked --release --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts incremental::reuse::measure_rechecked_parsing -- --ignored --nocapture --test-threads=1
```
