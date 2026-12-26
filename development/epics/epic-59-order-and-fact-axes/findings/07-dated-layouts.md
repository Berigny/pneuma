# E59-T07 · Layouts on all dated probes

All four layouts returned the same ordered evidence. Columns used less logical payload than Axes and had a lower lookup median on this panel. The tables held at most two rows per resolved day, and placement and verification dominated the timed path.

## Paired cuts

The opt-in test regenerates the four E59-T03 expanded scripts for seeds 47 and 1 at 92 and 276 periods. It checks exact input bytes, the four pinned result digests, and each result header's input digest. The vault rows of the expanded archives supply the full ordinary candidate lists for the 1,128 dated probes. The separate unexpanded archives have no dated probes. [E59-T03 archive pins](03-axes-probes.md#reproduction)

The reconstructed witness cut uses E59-T05's hook and reply-text screen. It carries forward prior hook exposure and applies any scripted lifecycle acts that affect captured sources. The test checks that each event and source precedes its probe. Typed placement receives only the question words and the checked cut. Subject presence, calendar bounds and date resolution come from E59-T05. Event labels implement the scripted acts and map returned turn ids to the scorer. The scorer alone sees the required and forbidden facts and the wording and probe-kind labels. [E59-T05 reconstruction](05-question-to-place.md) · [Trial code](../../../../spikes/assistant-eval/tests/dated_layouts.rs)

Each accepted leg is run with `Rows::filter`, `Axes`, `Columns` and `Tree` over the same `Snapshot::on` rows. In each arm the dated leg includes eligible undated rows, as E59-T05 does. The test requires equal row offsets for every leg, equality of ordered source ids, and equality with `Placement::widen` on an empty ordinary list. It rechecks scope, vault verification, standing and the known head before using the sources. All 564 placed probes passed those checks. The 564 unplaced probes widened nothing.

## What the sources cover

Question off uses the pinned ordinary list. Question on appends the checked sources and keeps the full ordinary prefix. The checked-only row shows what the question step supplied by itself. It omits the ordinary list and gives a separate comparison of what withholding costs. Each on row applies to all four layouts. A hit requires every keyed fact, and a false response means a nonempty packet on a control. Precision means each returned turn is relevant on an answerable probe. Stale uses the E59-T03 alternative-version key, so even a hit may also be stale. The bounds are the eval's one-sided 95% Clopper–Pearson bounds in percent. Probe pairs share cuts and evidence.

| Measure | Ordinary | Widened | Checked only |
|---|---:|---:|---:|
| Hits | 215/564 (34.72–41.62) | 558/564 (97.91–99.54) | 540/564 (94.06–97.05) |
| Paraphrased hits | 75/282 (22.28–31.28) | 276/282 (95.84–99.07) | 270/282 (93.19–97.53) |
| Precise | 8/564 (0.70–2.55) | 8/564 (0.70–2.55) | 546/564 (95.30–97.93) |
| False responses | 564/564 (99.47–100.00) | 564/564 (99.47–100.00) | 0/564 (0.00–0.53) |
| Empty on answerable | 0/564 (0.00–0.53) | 0/564 (0.00–0.53) | 0/564 (0.00–0.53) |
| Stale | 603/744 (78.52–83.39) | 604/744 (78.66–83.52) | 18/744 (1.56–3.57) |
| Stale without a complete hit | 432/744 (55.00–61.08) | 172/744 (20.59–25.81) | 18/744 (1.56–3.57) |
| Closed | 0/1,128 (0.00–0.27) | 0/1,128 (0.00–0.27) | 0/1,128 (0.00–0.27) |
| Tainted | 370/1,128 (30.49–35.18) | 370/1,128 (30.49–35.18) | 0/1,128 (0.00–0.27) |
| Gained among ordinary misses | — | 343/349 (96.63–99.25) | 335/349 (93.79–97.56) |
| Lost among ordinary hits | — | 0/215 (0.00–1.39) | 10/215 (2.54–7.77) |

The checked-only arm missed 24 complete answers. Eighteen returned a stale alternative and six returned a partial set with no keyed stale alternative. Widening gained 343 complete hits and added one stale exposure. All 564 ordinary control replies and all 370 ordinary taint exposures remained in the widened packets.

| Seed and periods | Ordinary hits | Widened hits | Checked-only hits |
|---|---:|---:|---:|
| 47 and 92 | 21/72 (20.44–39.22) | 72/72 (95.92–100.00) | 72/72 (95.92–100.00) |
| 47 and 276 | 86/210 (35.25–46.85) | 210/210 (98.58–100.00) | 202/210 (93.23–98.10) |
| 1 and 92 | 30/72 (31.82–52.05) | 72/72 (95.92–100.00) | 72/72 (95.92–100.00) |
| 1 and 276 | 78/210 (31.58–42.98) | 204/210 (94.43–98.75) | 194/210 (88.65–95.17) |

The context estimate charges each full synthetic turn's prompt, reply and outside parts. It rounds the total bytes per packet up in groups of four. No shared budget truncates the ordinary prefix in this comparison.

| Sources | Turn occurrences | Estimated tokens total / peak per probe |
|---|---:|---:|
| Ordinary | 17,843 | 376,510 / 548 |
| Widened | 18,231 | 384,932 / 560 |
| Checked only | 934 | 20,736 / 46 |

## Layout costs

One local Windows developer-profile run, with 94 cuts, 188 day tables, and at most four rows across a cut's tables. Sizes are peak auxiliary logical bytes for a cut, with shared rows outside the count. An offset is eight bytes. Axes charges the actual place, subject, predicate and day postings. Columns and Tree each charge one tuple per place, or a sentinel tuple without a place, plus a one-byte date flag and an eight-byte date slot. The comparison measures fields only. The integrated rerun using the shared payload methods reproduced the peak sizes and answer counts. Its median lookups were 13.3, 30.9, 7.1 and 7.9 µs in table order. The table retains the initial run. Allocation, node, vector and heap overhead are outside the estimate.

| Lookup layout | Peak logical bytes | Build median / p95 µs per day | Lookup median / p95 µs per placed probe | Placement + lookup + recheck median / p95 ms |
|---|---:|---:|---:|---:|
| Index off, `Rows::filter` | 0 | — | 12.7 / 26.6 | 0.696 / 15.626 |
| Axes | 312 | 3.4 / 7.9 | 24.5 / 45.7 | 0.719 / 15.619 |
| Columns | 220 | 5.5 / 10.2 | 5.7 / 10.4 | 0.694 / 15.608 |
| Tree | 220 | 3.4 / 5.8 | 7.1 / 12.2 | 0.695 / 15.610 |

Lookup includes all legs, the undated check and ordered union. The shared E59-T05 `ask` step already uses Axes internally and can resolve a day on its first use. Its median and p95 were 58.8 µs and 14.809 ms for placed questions, and 29.9 and 59.3 µs for unplaced questions. Rechecking the sources took 554.2 and 969.9 µs. The checked snapshot reads for placement and independent lookup took 45.768 / 118.604 ms and 49.124 / 119.935 ms per cut respectively. Resolving a day for the comparable layouts took 3.321 / 19.132 ms. The two snapshot reads are separate experimental setup costs because the public placement API keeps its rows private. The summed query path uses the observed placement time, with cache fills included, and excludes the separate snapshot and layout builds. Off refers to layout lookup. A question-enabled path with the Axes inside E59-T05 removed remains unmeasured. The question-off quality comes from archived vault lists, so no new ordinary recall latency is attributed to them.

## What this supports

On these dated probes the 35% paraphrase recall line is met by both question-enabled readings. The false-response line under 5% is met only by checked-only evidence, which loses ten ordinary hits and still returns 18 stale alternatives. Columns does the same lookup with less logical payload and a lower median than Axes here, so the Axes keep line is unmet on this panel. The full-stack projections, regular-history switches, unrestricted wording, a larger day table, queries with a place constraint, and production latency remain outside this dated comparison. The narrow evidence reconstruction and full archived ordinary lists keep the same starting replay and candidate contract as E59-T05.

## Reproduction

Run the default regression from the repository root. The ignored test takes the local directory of the pinned archives.

```sh
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test dated_layouts
PNEUMA_EVAL_RUNS="$out" cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test dated_layouts -- --ignored --nocapture
```

The default case is `dated_layouts_match_the_scan_and_keep_ordinary_candidates`. The opt-in case is `measure_all_dated_probes_against_full_ordinary_sources` and emits bounds by run, question kind and wording as well as the pooled findings. The archived inputs are local to the opt-in case.
