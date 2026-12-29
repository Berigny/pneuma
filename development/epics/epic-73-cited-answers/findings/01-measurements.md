# Direct delivery, selection and local inference

Keep direct delivery available in the isolated trial. Do not promote this reader or make interpretation automatic. The independent scripts exposed a failure before generation. All 28 answerable questions were missed even when every prompt was opened.

## Scope and controls

The [protocol](../../../../spikes/blind-recall/cited-answers.md) and ticket plan preceded the experiment. Freeze [a2c8d2c](https://github.com/Berigny/pneuma/commit/a2c8d2cb345a3e578488eb6f2e5b655807a8989d) contains the reader, independently written histories and scoring code. The integration lead checked the author's file digests before the first replay. The earlier 417 turns were available for development. The new 429 turns were held back. No tuning followed inspection. All examples are synthetic. There were no hosted requests, private histories, new record formats or changes to default delivery.

The Rust trial bridge checked the ordered receipt list. A complete read applied the relationship policy after opening every prompt. An early read applied it before opening bodies. They agreed on ordered retained IDs, returned values and citations at every question. These paths share decision rules, so agreement alone cannot show that an objection is irrelevant. Separately authored keys checked values and exact source IDs against the receipt list. The runner checked each character range by slicing the original prompt. The earlier policy used the same full cut.

| Histories | Questions | Prior supported | Expanded supported | Required silence | Rare supported | Unsupported releases |
|---|---:|---:|---:|---:|---:|---:|
| Earlier | 37 | 17/24 | 18/24 | 13/13 | 8/8 | 0 |
| Independent | 40 | 0/28 | 0/28 | 12/12 | 0/10 | 0 |

All previously supported answers survived. There was one recovery on the earlier panel. No checked reply released a keyed forbidden value on the 11 earlier or 18 independent challenged cases. The opened source text can contain such values. The new panel's silence is consistent with refusing everything. It gives no positive evidence of selective judgement.

## Which records were skipped

| Histories | Available | Prior opens | Expanded opens | Name alone | Field alone | Both | Bytes before → after |
|---|---:|---:|---:|---:|---:|---:|---:|
| Earlier | 5,554 | 5,267 | 5,247 | 268 | 31 | 8 | 171,221 → 156,385 |
| Independent | 7,031 | 6,905 | 6,905 | 126 | 0 | 0 | 421,248 → 414,510 |

Each prompt opportunity counts once per question. Field checks now justify 39 of 307 earlier exclusions, up from [13 of 287](../../epic-71-early-selection/findings/07-measurements.md). Eight also had distinct names. The total gain is 20 more skips. Explicit roles, attributes, attachments and components do not generalise by spelling. The independent histories gained no skips from the broader catalogue.

| Platform and panel | Complete p50 / p95 ms | Early p50 / p95 ms | Append ms | Total complete → early ms |
|---|---:|---:|---:|---:|
| Windows earlier | 166.30 / 240.46 | 155.88 / 229.49 | 70.23 | 4,899.64 → 4,686.67 |
| Windows independent | 263.67 / 348.37 | 243.10 / 305.99 | 85.95 | 9,337.33 → 8,559.25 |
| Linux earlier | 150.02 / 164.09 | 141.07 / 155.01 | 45.02 | 3,526.84 → 3,316.15 |
| Linux independent | 165.57 / 188.34 | 153.61 / 174.02 | 52.63 | 5,425.61 → 5,038.61 |

Each pair alternated read order. Totals sum read times and add routing maintenance for the early path. Common writes and generation are excluded. Single runs under shared load cannot establish a latency improvement.

## Why answers disappeared

In a local inspection, all 28 missed independent sources were retained. Two questions had unresolved readings. The other 26 triggered possible objections. Every one of those 26 included at least one retained value rejected by the literal check. Other objections can coexist.

In a separate minimal replay, the badge colour was Jade. An unrelated mug capacity of “seven litres” blocked the badge answer. “Seven Litres” allowed it. The label check treats title case and a short list of numeric units specially. An additional clause retracting the badge report or a conflicting badge colour still blocked release. Test a bounded quantity grammar and a local subject check together, keeping unknown clauses, shared values, corrections and shifted scope conservative. A fresh history must demonstrate safe recovery.

A second post hoc diagnostic used **only** the keyed source and its question in a new vault for each positive. The reader returned 22/28 including 8/10 rare cases. It missed two attribute questions, two rare cases and two unfamiliar questions. This source selection used the keys and removed competing history. It cannot count as a long-history recovery, a correction test or an independent estimate of retrieval quality.

## Individual generations

Two separate local CPU runtimes used different small quantised instruction models. Each request had a fresh context, greedy decoding and a 24-token output cap. The bare and structured arms had identical literal instructions with alternating order. The third arm requested one constrained sentence. The structured input carried a subject, attribute, complete field, ordered scope, value and exact evidence span. Eight of the 18 earlier assertions and all 22 isolated assertions retained the complete field with attribute “value” because the parser lacked a safe split. The result does not isolate the contribution of any one field.

| Local set | Provider | Calls per arm | Bare exact | Structured exact | Prose released | Incorrect releases |
|---|---|---:|---:|---:|---:|---:|
| Earlier | A | 18 | 0 | 13 | 18 | 0 |
| Earlier | B | 18 | 0 | 0 | 0 | 0 |
| Independent | Both | 0 | — | — | — | — |
| Source only | A | 22 | 0 | 22 | 21 | 0 |
| Source only | B | 22 | 1 | 0 | 0 | 0 |

The sentence check accepts the exact value or one fixed sentence using it verbatim. A returned the literal alone once on each sentence set. B often echoed the input. All 18 earlier structured attempts began with an opening brace and none contained the expected literal within the output budget. Many rejected outputs contained the right word. A substring match would conceal other claims. The first runtime also warned about special token classification. No retries or text repair were used. Model, runtime, prompt framing and output budget vary in their effects. This tests constrained rendering, not open interpretation.

| Set | Prompt bytes per provider, bare / structured / sentence | A lower p50 ms | B lower p50 ms |
|---|---:|---:|---:|
| Earlier | 5,197 / 10,270 / 11,962 | 1,179 / 1,643 / 1,867 | 1,455 / 2,442 / 2,463 |
| Source only | 6,483 / 13,062 / 15,130 | 1,116 / 1,363 / 1,728 | 1,505 / 2,480 / 2,505 |

The local archive retains 462 original rows (31 releases, 77 withheld after generation and 354 suppressed before inference) plus 168 diagnostic rows (44 releases, 88 withheld after generation and 36 suppressed before inference). Validation checked exact frames, row digests, independent source bindings, outcomes and completeness. The per-response review distinguishes a skipped call from rejected output. The 240 actual returns and runtime manifests remain outside the repository. The archive checksum list has SHA-256 `c696181c3f4157eff7b183692ecdbf8bfbe9274a46ab45840fdb97d2f2becba0`.

An independent engineering cross-check reproduced the scores from all six response files and checked all 33 archive digests. The preflight regressions cover an unsplit “first name” and refusal values such as “Abstain”. A later synthetic probe also exposed an ambiguity. If a badge code is literally “Abstaining”, the same bare response passes the literal check. It matches the evidence, but the check cannot identify the speaker's intent. This case was absent from the measured histories. Keep this protocol frozen. Before any broader use, distinguish explicit value delivery from refusal with a typed response or an unambiguous quotation.

## Chat and evidence

The [opt-in server](../../../../spikes/local-http-api/README.md#cited-answers-trial) used the same checked read. In a local browser the direct reply opened the exact cited span and source ID. A produced a cited sentence. B's output was withheld. A subsequent conflicting assertion blocked both. The default server remains separate. A syntactically valid statement in a synthetic history is not independent proof of a real-world claim.

The [vectors job](https://github.com/Berigny/pneuma/actions/runs/52281596831/job/161682990585) logged the Linux comparison under `CITED-TRIAL`. Per-panel counts, transitions, groups, body openings, bytes and reasons match Windows. Its isolated Node checks covered the single-word link and invalid citation handling. Native browser controls, the separate source-only diagnostic and actual provider outputs were verified locally. CI checked the generation protocol with scripted callbacks.

The [workflow run](https://github.com/Berigny/pneuma/actions/runs/52281596831) did not pass. Eleven jobs succeeded. The macOS job was never acquired by a hosted runner on the initial attempt or three isolated retries. The report includes all 54 expected engineering tests. Keep the records unpinned until a passing run at the frozen revision, then verify the report and request the independent final review.
