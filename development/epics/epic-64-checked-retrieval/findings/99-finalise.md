# Review of the four retrieval trials

**Keep the current reader.** The clearest next improvement is to ask once when a missing cue could settle an identity, preserve where the answer came from and otherwise stay silent. A long-lived assistant should distinguish a dated report from a present instruction. The latter needs stronger evidence when part of the history has disappeared.

## Evidence

The engineer records cite [run 52020635047](https://github.com/Berigny/pneuma/actions/runs/52020635047) on `4d5f2e6b3371f1f05e5b488d651d453c55fea5d6`. Its `vectors` test report has SHA-256 `c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1`. Each pin names its passing cases. The release timings and historical joins are local measurements. All four comparisons use synthetic data and run independently.

| Comparison | Observed result | Limit on adoption |
|---|---|---|
| [RULE-64-01](../tickets/E64-T01-selective-layouts.md) · [Index layouts](01-two-keys.md) | At 50,000 repeated offsets and 1,000 reads per build, two keys led the selective mix at 28.949 µs against 40.350 µs. Four axes led the stress mix at 139.330 µs against 512.571 µs. | Scans led all one-read cells. The [checked projection](01-checked-cost.md) found no stable overall gain. A place key alone might explain the stress win. |
| [RULE-64-02](../tickets/E64-T02-same-name.md) · [Same names](02-same-name.md) | Explicit scope and one neutral clarification each recovered 8/9 eligible answers across 15 probes. The former missed a synonym and the latter lacked two cues. Neither served a blocked source or chose a wrong identity. | A full name, shared workshop or known answer cannot establish identity. Require a checked link to the opening entry. The reader assumes one such entry per session. |
| [RULE-64-03](../tickets/E64-T03-rare-retention.md) · [Old reports](03-rare-retention.md) | Attribution gave 5/8, 4/8 and 4/8 distinct holdouts at 23, 92 and 456 periods. Independent agreement gave 1/8 throughout. The older 12-target panel stayed at 4, 5 and 6 hits. | The 60% goal was exceeded only on the earliest holdout cut. Losing the newer contrary reply revived an older report. Withholding across every later verification gap in the same journal lost unrelated answers too. |
| [RULE-64-04](../tickets/E64-T04-correction-scope.md) · [Corrections](04-correction-scope.md) | Targeting a unique, current assertion raised 23/36 to 34/36 on eligible probes. Both arms withheld on 25 unresolved questions and 17 silence controls. The six analogues of the earlier disputed probes stayed unresolved. | Both use the same veto for an invalid chain. Both gave a stale answer after erasure of all four records followed by live recapture. The new pair proves that the old value was said again. Its currency remains unproven. |

Independent review found a potential transfer of notes after erasure and two impossible scoring citations. The revised attribution follows the original capture chain and checks the witness and grade. The two mismatched cases now require silence. Every eligible correction example checks its supporting prompt and reply before scoring. The review also prompted the erasure-order test and an explicit count of revivals. The adverse findings count against product adoption. The experiments preserve them as regression cases.

## Can the four-axis index pay for itself?

The four fields here are place, subject, predicate and start day. The [two frames of the subject walk](../../epic-60-retention-and-abstention/findings/06-class-affinity.md) are a separate question about routing. The index selects the same evidence in the same order. It had no avenue to add an eligible answer.

The [original 200 rare questions](03-rare-audit.md) sit inside 1,410 probes. The [harness](../../../../spikes/assistant-eval/src/harness.rs) counted 1,410 successful use-event submissions. Independent review caught that [duplicates also succeed](../../../../crates/pneuma-vault/src/vault.rs). For the fixed caller, [use records](../../../../crates/pneuma-recall/src/recall.rs) depend on the timestamp and set of hit record IDs. Reconstructing those keys from the pinned trials gives **564 distinct events and 846 duplicate attempts**. Grouping reads by the pre-write head within each period gives 646 groups. Of these, 380 have one question, the median is one, p95 is seven and the maximum is ten. The scripts have 94 batches of 15. Those batches cross head changes. [Projection](../../../../spikes/lasting-facts/src/axes.rs) requires the accepted fact's read position to match the head. The [old layout trial](../../epic-59-order-and-fact-axes/findings/07-axes-measure.md) placed 1,316 questions using only the predicate.

### Weighting by the observed reuse counts

The [reuse report](../../../../spikes/assistant-eval/reuse_report.py) checks the four historical file pairs. There were 380, 73, 65, 59, 17, 18, 17, 13, 3 and 1 groups of sizes one through ten respectively. In a separate local release run, each reader and mix ran at every one of those ten sizes. For each of 24 rounds, weight the total batch time at each size by its group count and divide the sum by 1,410. The table shows p50 / p95 of these 24 weighted means in µs per read, including rebuild. Only the reuse distribution comes from the original trials. The indexed rows and the two query mixes remain those of the controlled layout comparison.

| Rows | Mix | Scan | Two keys | Four axes, shortest slice |
|---:|---|---:|---:|---:|
| 99 | Selective | 2.57 / 5.94 | 5.55 / 11.38 | 10.09 / 15.83 |
| 99 | Stress | 3.00 / 6.22 | 8.04 / 21.68 | 12.74 / 28.80 |
| 10,000 | Selective | 178.31 / 311.80 | 681.91 / 817.17 | 884.52 / 1,005.39 |
| 10,000 | Stress | 205.10 / 335.42 | 730.60 / 867.20 | 847.59 / 930.96 |
| 50,000 | Selective | 1,311.33 / 2,571.41 | 5,738.23 / 9,483.15 | 6,865.23 / 9,443.86 |
| 50,000 | Stress | 988.78 / 1,562.51 | 4,070.72 / 4,398.21 | 4,525.03 / 4,903.91 |

To reproduce in a disposable copy, use the [timing loop](../../../../spikes/lasting-facts/tests/selective_layouts/two_keys.rs) from the measured commit. Change `for reads in [1, 1000]` to `for reads in 1..=10`. After the push into `s.amortized`, outside the timers, emit `eprintln!("weighted,{n},{mix},{reads},{round},{arm},{}", build + elapsed);`. Redirect standard error from the [release test](01-two-keys.md#reproduce) to a UTF-8 log. Run `python3 -I spikes/assistant-eval/reuse_report.py DIR LOG` from the review revision using the same input directory as [the rare audit](03-rare-audit.md). Without LOG the report checks only the reuse counts. The original scripts remain unchanged.

### What if reuse were higher?

As a local sensitivity check, repeat the [two-key timing command](01-two-keys.md#reproduce) in a disposable copy of the measured revision, changing only `for reads in [1, 1000]` to `for reads in [15, 100]` in [the timing loop](../../../../spikes/lasting-facts/tests/selective_layouts/two_keys.rs). All 36 cells completed with ordered parity. These are hypothetical unchanged cuts. At 50,000 repeated offsets, observed batch-average p50 / p95 µs per read including build were

| Mix | Reads | Scan | Two keys | Four axes, shortest slice |
|---|---:|---:|---:|---:|
| Selective | 15 | 1,082.76 / 1,877.33 | 738.23 / 1,027.50 | 869.18 / 1,151.49 |
| Selective | 100 | 785.61 / 890.26 | 98.21 / 107.51 | 126.88 / 144.36 |
| Stress | 15 | 935.35 / 1,159.99 | 849.67 / 964.82 | 702.13 / 794.63 |
| Stress | 100 | 952.04 / 1,049.34 | 375.89 / 435.86 | 159.34 / 174.32 |

The stress pattern has a place-only query or union leg in 40% of requests. The large panels repeat 241 undated templates. The checks establish a workload worth testing. They cannot establish a contribution from the date axis, a universal crossover, or the frequency of that workload. The four axes cost 3.125 MB of auxiliary logical payload at 50,000 offsets, 11.6% over two keys. Peak memory remains unmeasured.

## Handoff

- **E15** should measure the number of independent region requests *inside one immutable read*. Compare the scan, two keys, an added place order and all four on distinct dated claims. Exercise overlapping regions, broad queries, dissenting sources and erasure between reads. Count build, verification, assembly, peak memory and tail latency. Keep every grade, scope, veto and citation unchanged. Reuse across log changes would require proof of precise invalidation.
- **E16** should keep the source and date visible. Seek one missing cue in neutral words. If the evidence is absent, distinguish a newly supplied statement from a recalled one. Do not use an old value to suggest an answer. Withhold present instructions when current authority is unresolved.
- **E47** should score separate held-out histories for distinct facts and repeated probes, clarification cost and refusal, genuine replacements and stale recaptures. The six assisted reports do not raise the unaided 82/200. The estimate for source text inspected fell by 75.3% with explicit scope and 55.7% with clarification, excluding build and dialogue. Measure full cost before using those estimates to size a context budget.

No change to store bytes, erasure, shipped rules, the evidence threshold or tools follows from these trials. A proposal to retain any link across erasure would need separate owner review.
