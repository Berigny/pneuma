# Subject boundaries and quantity results

**Keep direct citations as the trial default.** The reader can quote common measurements and no longer loses a badge colour when a different named subject has a capacity of “seven litres”. Quantity interpretation transferred to new histories. The extra subject checks helped the development histories only. Seven of eight new delayed facts still went unanswered.

## What changed

[Implementation 3aa6d61](https://github.com/Berigny/pneuma/commit/3aa6d61d07be290a5ad6ef171b71fd25cc5c5493) follows the [protocol](../../../../spikes/blind-recall/scoped-objections.md). The [prior run](../../epic-73-cited-answers/findings/01-measurements.md) supplies the development questions and the baseline policy. It remains a separate record. The two new histories were authored independently. Their file digests matched the author handoff before the local freeze. The integration lead first read and ran them after the freeze. These are the first integrated outcomes.

1. **Quantities.** Check whole numbers in digits from 0 to 9,999 or written English from zero to ninety-nine, with a compatible unit and grammatical number. Keep existing explicit mixed-fraction lengths. Preserve the value, original prompt ID and character range. Prefer a known compound attribute over a final word split. No arithmetic or conversion can settle different reports.
2. **Subject checks.** A complete positive about a separately named item can sometimes be excluded when an explicit place name begins with “Old”. It cannot become a source through this exception. Keep role overlaps, shared values and vague or adverse statements. With measurements enabled, distinguish physical quantities from colour for the same object or two known distinct object families. A different noun alone proves nothing.
3. **Delivery.** Direct mode uses no model. Optional interpretation receives only the checked assertion and question. In chat it must return the single approved sentence quoting the value. A bare response can be indistinguishable from a refusal. Direct delivery still permits a verified literal code.

Preflight controls check embedded subject names in places, extra spaces in shared values and the compound attribute “mesh size”. The browser trial on a local throwaway vault returned the original “Jade” and “seven litres” with their respective source IDs. Selecting interpretation produced a checked sentence, then a conflicting badge colour blocked the answer. This single local exercise does not estimate provider accuracy.

## First replay

| Panel | Turns | Answerable | Prior | Quantities only | Subjects only | Combined | Required silence | Rare facts |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Earlier control | 417 | 24 | 18 | 18 | 18 | 18 | 13/13 | 8/8 |
| Previous misses | 429 | 28 | 0 | 8 | 0 | 15 | 12/12 | 6/10 |
| Fresh boatyard and bakery | 430 | 24 | 0 | 7 | 0 | 7 | 16/16 | 1/8 |

The first two panels were available during development. The last was unseen. The early path and full-body reference agreed on ordered retained IDs and complete assertions for all 117 questions. These paths share the decision rules. Scoring separately required the exact expected literal and source ID, with the quote checked against the original prompt. All 18 previously supported answers survived. No arm released an unsupported answer. All 41 required silences held. These small, controlled comparisons provide no production guarantee.

On the fresh panel, six successes were direct questions or checks with an unrelated measurement before or after the fact. One was a delayed single mention. The remaining 17 positives were seven rare facts and two each involving components, unfamiliar wording, shared values, locations and opposition on a different subject. In the combined reader four misses had no resolved reading and thirteen triggered a possible objection.

## Earlier questions as possible objections

For this **post hoc diagnostic only**, the local script kept the frozen selected cut except for previous question-mark turns with no proposed reading. It reran delivery in memory at the original question, without adding evidence. Eleven more fresh positives came through, including five rare facts. Six more development positives came through, including four rare facts. All keyed holds in those scripts remained held. These additional answers are excluded from the measured results. The diagnostic changes history and does not demonstrate that unrecognised questions are safe to remove.

A separate local counterexample confirmed the risk. After a recorded badge colour, “I withdraw the badge colour I gave for Kite in Bay. Did you hear that?” kept the frozen reader silent. Removing that turn returned the withdrawn colour. Do not enable the diagnostic filter.

An unanswered question such as a request for a previously described length can block later recall about another named item. A question can also retract or dispute evidence. The next experiment should separate neutral requests from embedded assertions, negation and corrections, with fresh positive and adverse cases before giving any exclusion authority.

## Cost and verification

| Windows local | Full → selective prompt opens | Full → selective p95 ms | Full → selective total ms |
|---|---:|---:|---:|
| Earlier | 5,554 → 5,247 | 187.93 → 177.65 | 4,174 → 3,986 |
| Previous misses | 7,031 → 6,905 | 233.20 → 229.74 | 6,599 → 6,483 |
| Fresh | 6,837 → 6,837 | 216.91 → 203.38 | 5,483 → 5,196 |

Read order alternated. Totals include maintenance for the selective path and omit common writes and generation. No body openings were saved on the fresh panel. Differences in a single timing sample do not justify a speed claim.

To reproduce, build the [trial bridge](../../../../spikes/local-http-api/README.md#cited-answers-trial) and supply its absolute path and a new directory outside the checkout.

```sh
python3 -I -B -X utf8 spikes/blind-recall/scope_run.py "$BRIDGE" "$OUTPUT"
```

The local archive holds three source-linked case files, the diagnostic script and its output, and a per-question review. The SHA-256 of the six-file checksum list is `ec7fbdf1814cfc65cdade75b977c580d461b84673dec830ffbef444c2f409f62`. It contains scripted data only.

The [Linux vectors job](https://github.com/Berigny/pneuma/actions/runs/52382384101/job/162025949920) logged `SCOPED-TRIAL` summaries for all three panels. The per-panel decisions, transitions, group counts, turns, opens and bytes agreed with Windows. Full and selective Linux p95 times on the fresh panel were 170.79 and 158.60 ms. Both opened every body. CI exercised the actual Rust trial bridge and checked citation and interpretation controls. The browser, local model exercise and question-removal diagnostic were separate local checks.
