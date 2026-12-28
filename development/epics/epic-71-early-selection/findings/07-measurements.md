# E71 · What changed before and after reading a source

**Recommendation** Keep selection experimental. Explicit relationships recovered four supported answers on a new set of questions. Reading fewer bodies preserved those answers but saved only 5.2% of prompt opens. Passing a bare value to a small local model lost 13 of the 17 supported answers under exact scoring.

[Experiment revision](https://github.com/Berigny/pneuma/commit/b8029f7aec6d5d36ddaab3227d6531b7109bb4ae) · [CI](https://github.com/Berigny/pneuma/actions/runs/52245157654/job/161563418750) · [Protocol](../../../../spikes/blind-recall/early-selection.md) · [Selection](05-compare.md) · [Generation](06-inference.md)

## Evaluation order and limits

The panel author worked separately from the reader authors. A synthetic label changed before opening, as [recorded](04-histories.md). The combined tree `20cb7e6164efcaa6f876b7a280f883fbbb158bde` was fixed before the integrated run on the new questions. We checked known examples first, ran both readers against the same cuts, then ran local inference on the recorded packets. The published revision differs from that tree only by one portable build path in the bridge documentation. No changes to the reader or questions followed inspection. Keep these now-public scripts as regression cases. They are separate from the sealed E67 study.

Each session starts with an empty synthetic vault and disposable keys. The trial runs through the Rust HTTP bridge. It records a fixed acknowledgement for each prompt. Replies cannot become evidence, and generated text never affects a later turn. This measures a controlled replay and a subsequent provider comparison. It does not time the browser or an interactive dialogue.

## Answers with exact sources

| Script | Questions | Prior support | With relationships | Required silences kept by all | Newly supported / lost |
|---|---:|---:|---:|---:|---:|
| Earlier wording | 48 | 12/25 | 14/25 | 23/23 | 2 / 0 |
| Extended histories | 41 | 27/30 | 29/30 | 11/11 | 2 / 0 |
| Independent histories | 37 | 13/24 | 17/24 | 13/13 | 4 / 0 |

Support requires the keyed literal and the correct earlier source. Both relationship readers agreed on retained IDs, answers and citations at each cut. They share the final answer check, so agreement alone cannot establish that an objection is harmless. The keyed results found zero unsupported packets. No forbidden value was exposed on the 11 independent challenges that named one.

The independent histories contain 212 and 205 user prompts. The prior and new readers both recovered all eight single mentions after 198 or 190 intervening prompts. This does not recover the five rare misses on the older wording test. The improvement came from related objects (0 to 3 of 4) and ordinary direct questions (4 to 5 of 9). Both supported 1 of 2 corrections and neither resolved the indirect question.

Six misses remained because the reader could not exclude an objection. The first history has the whisk handle, timer dial edge and corrected tray lining at zero-based positions 67, 150 and 204. The second has dial colour, atlas cover and datum stamp at 10, 87 and 146. The remaining miss was the indirect badge question at 208 in the first history. A hold on an answerable question counts as a miss throughout.

## Acquisition cost

Each pair below shows complete then early. Counts are cumulative opens of prompt bodies over all cuts. Bytes measure the UTF-8 source text read. Context counts only the cleared literal bytes before provider framing and was identical for each pair. The favourable control contains 120 deliberately separable distractors and a late objection.

| Script | Opens | Source bytes | Context | Fewer opens |
|---|---:|---:|---:|---:|
| Earlier wording | 129 → 122 | 4,911 → 4,639 | 71 | 5.4% |
| Extended histories | 4,551 → 4,233 | 133,667 → 119,347 | 178 | 7.0% |
| Independent histories | 5,554 → 5,267 | 171,221 → 156,964 | 128 | 5.2% |
| Favourable control | 287 → 7 | 8,321 → 300 | 10 | 97.6% |

CI repeated the independent and favourable vault trials on Linux. Counts, bytes, keyed outcomes and changes agreed with Windows. The favourable control had two supported answers and one required silence. For the two older scripts CI checked answers in memory. The older vault timings are additional local checks. We replayed `long_panel.histories()` through `early_chat.run`. Each `wording_panel.cases()` history got its own vault. After each read we mapped receipts back to the original IDs and days, preserved its list of permitted citations, and compared both packets with `compare_case`. That preserves even the question written as a request ending in a full stop.

### Why so many bodies stayed in scope

A local diagnostic replay counted each earlier row at each question once. Of 5,554 opportunities, 705 rows lacked a simple exclusion field, 29 more were protected and 527 more had no resolved question field. Of the remaining retained rows, 3,996 had a requested or offered field outside the relationship table and 10 stayed for other reasons. In 3,321 of those 3,996, the table lacked both sides. For 274 of the 287 omissions only the distinct named subject justified the skip. On 13, the offered field was demonstrably separate from all requested fields. Eleven of 37 questions saved no opens. The 3,996 rows are candidates for investigation, not guaranteed savings.

The directory still checks the whole ordered receipt list. It relies on a trusted synthetic capture caller, an append-only session and temporary metadata. It does not establish safety for arbitrary writers, concurrent edits, erasures or persistent indexes. Keep unknowns, disputed values and changing scope available for checking.

### Time in milliseconds

| Host and script | Read p50 | Read p95 | Vault p95 | Route p95 | Early append total | All reads plus appends |
|---|---:|---:|---:|---:|---:|---:|
| Windows wording | 4.65 → 3.84 | 10.11 → 9.86 | 4.16 → 3.21 | 0.01 → 0.41 | 23.71 | 261.35 → 258.11 |
| Windows extended | 204.39 → 171.86 | 285.08 → 245.13 | 46.06 → 41.23 | 0.05 → 2.18 | 59.22 | 6246.26 → 5689.53 |
| Windows independent | 208.69 → 189.52 | 269.96 → 248.15 | 57.10 → 52.84 | 0.05 → 1.77 | 76.72 | 5387.06 → 4988.11 |
| Windows favourable | 36.56 → 6.52 | 54.46 → 8.88 | 34.28 → 4.00 | 0.03 → 2.23 | 22.84 | 112.21 → 43.92 |
| Linux favourable | 9.92 → 2.33 | 11.96 → 3.63 | 2.90 → 0.60 | 0.02 → 0.81 | 11.69 | 27.86 → 19.05 |
| Linux independent | 98.49 → 91.53 | 109.86 → 101.85 | 4.82 → 4.49 | 0.04 → 1.04 | 39.62 | 2307.30 → 2162.32 |

Read time covers selection, bridge round trip, body checks and decision. Vault time includes local HTTP. Totals charge the early path for maintaining metadata on every turn. Both exclude the shared capture write, vault startup and generation. Read order alternated at successive probes or, for the wording cases, across histories. Each row represents a single pass and cannot establish a general latency gain. A separate Linux pass before the documentation correction measured 110.10 → 102.12 ms p95 and 2,330.44 → 2,179.32 ms total on the independent set. Only the corrected revision supplies the ticket captures.

## Local inference after the replay

A single small local CPU provider made 74 generations, two per question. The recent arm received up to six earlier prompts. The checked arm received a bare verified literal or no report. Both received the same instructions. The released row reuses the checked generation, withholding anything that differs from the verified literal. The scorer also checks its source position.

| Output | Exact answers | Rare exact | Required silence | Misses marked silent | Other mismatches | Prompt bytes | p50 / p95 ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| Recent, raw | 8/24 | 0/8 | 2/13 | 0 | 27 | 20,147 | 1,204 / 1,829 |
| Checked, raw | 4/24 | 2/8 | 1/13 | 2 | 30 | 10,663 | 809 / 1,544 |
| Checked, released | 4/24 | 2/8 | 13/13 | 20 | 0 | same | same |

The raw answers missed the required `SILENT` marker on 11 and 12 of 13 holds respectively. A mismatch includes extra prose, a differently worded refusal or a changed value. Raw exactness checks literal text only. It supplies no evidence of an answer's source. Checked prompts used 47.1% fewer bytes, but only four of 17 available answers survived generation and release. The release check prevented unsupported output on this script at a cost of lost useful answers.

The [adapter](../../../../spikes/blind-recall/generate.mjs) used a fresh context of 1,536 tokens with four CPU threads, temperature zero, seed 42 and a 24-token response cap. The local runtime was version 3.22.5. The model had 0.5 billion parameters in Q4_K_M weights. A startup warning reported that the runtime changed the control type of an end token. All requests returned nonempty text. The effect of this warning on the scores is unknown. Timings exclude initial weight loading. The runtime, entry module and weights remain outside the repository. For inference, CI tested protocol and scoring only. The reviewer verified the saved aggregates and file hashes. Individual generations were discarded, preventing independent rescoring. Preserve per-question responses in a disposable synthetic run archive for the next comparison. These measurements cannot establish provider-independent behaviour.

- Weight file SHA-256 `74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db`
- Local entry module SHA-256 `c9377634332495af2880fed9371a9c0a4b2540cc31659ba48eaa5539206d34ec`

## Next comparison

For a closed factual question, compare direct delivery of the verified literal and citation with generation from a structured assertion containing the subject, attribute, scope, value and source. Abstain before generation when evidence is unresolved. Test new subjects and objection wording with an independent author. Measure the additional exclusions from checked relationships separately from named-subject skips before investing in a persistent index. Keep shipped behaviour unchanged.
