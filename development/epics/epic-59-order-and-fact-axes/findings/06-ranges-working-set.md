# E59-T06 · Read the working set from ranges

`brief::assemble_ranges` supplies project candidates to the same E52-T05 assembler as the plain list. It reads one descendant interval for each top-level block. A row with no placed source stays in the ordinary project list, so the range reader preserves the original refusal reasons as well as the placed facts. Each question region intersects its own axes before joining the union. Overlapping ranges and several places of one row select that row once. Repeated occurrences in the original list retain the original assembler's diagnostics.

Question-only rows must have every citation in the requested scope before they can enter the question ranges. The caller still decides which dated claims hold and which topics are undecided before supplying rows. The assembler repeats the proof, scope and current-state checks. It keeps the original conflict and lasting lists, hit order, estimate, four shares and 1,024-token eval budget. There is no new write path.

## Local checks

`brief_ranges` imports the 23 E52-T05 vector cases without changing them and compares the list and range result wherever a case assembles a set. Five focused cases check budgets and shares over time, the union of overlapping regions, taint, withdrawal and missing evidence, a conflict whose query selects just one side, scope, a different fold at the same seq, and an exact name in the revised predicate list. A difference in placed content, refusal reasons, estimated cost or output bytes fails the comparison.

## Measurement method

The dedicated assistant-eval test regenerates seeds 47 and 1 at 92 and 276 periods and captures their witnessed hook inputs into throwaway vaults. The generator's four byte digests matched the archived `plain-S-P.jsonl` files. The reader sees the prefix through the first probe of each probe period, after that period's scripted withdrawals or erasures. A generator label is used only to translate an act into the ids of records already captured. Readers receive the fold, exact index, vault checks, reply bytes and the question at that cut. The script's key, its table of expected facts and later turns do not enter either reader.

The measurement reuses the predicate lists and source reader from E59-T09. The revision-zero input follows E59-T04's hook-source policy. E52-T07's 22 matches were wording matches inside pasted chats and supplied zero eligible facts. The source decision requires an independently verified original bound to each pasted assertion. These fixtures supply no such originals. Adding those matches to the timed fact pool would change the admission policy and the candidate population. [E52-T07's counts](../../epic-52-lasting-facts/findings/02-rerun.md) · [Source decision](../../../../docs/decisions.md#which-sources-can-support-a-lasting-fact)

The revision-one witnessed input counts every distinct fact that the reused reader found at any measured cut. Its timed population comparison hands all checked candidates at the cut to both readers for the same assembly checks. The separate current input keeps the facts that E59-T09's replacement-by-word reading says hold before assembly. The populated comparisons use the first probe's listed predicate where available. The ordinary hits are the same in both arms of each comparison.

These are local Windows developer-profile measurements. Capturing and folding the history, deriving and resolving facts and obtaining ordinary hits are outside the timers. The plain time starts with the candidate list ready. The range build time starts with the same rows ready and is shown separately. The range assembly timer starts with the postings in memory. Each cut supplies one sample per arm, alternating which arm runs first. Timings use wall-clock microseconds. P95 is the nearest-rank observation. Each recorded check and text read was counted through the same wrapped interfaces on each arm. The range counts charge an interval lookup even when it is empty. Comparisons count the two binary searches and postings count entries scanned after the searches. Rows count each selected candidate once per cut.

## Observed costs

The four runs covered 94 cuts. The revised reader found 106, 308, 105 and 324 distinct witnessed facts, respectively, reproducing E59-T09's total of 843. The original predicate list had no eligible hook fact. Every timed pair produced the same bytes and made the same number of verifier and text calls.

| Seed | Periods | Candidate input | Cuts | Peak rows | Rows read by each | Interval lookups / comparisons / postings | Verifier calls and text reads, each | List median / p95 µs | Range median / p95 µs | Range build median / p95 µs |
|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 47 | 92 | Revision 0 | 12 | 0 | 0 | 312 / 0 / 0 | 19 | 22 / 2,926 | 45 / 2,728 | 3 / 5 |
| 47 | 92 | Revision 1, witnessed | 12 | 99 | 680 | 324 / 4,536 / 722 | 699 | 32,611 / 94,633 | 44,027 / 83,587 | 627 / 1,428 |
| 47 | 92 | Revision 1, current | 12 | 81 | 574 | 324 / 4,374 / 616 | 593 | 33,330 / 60,352 | 33,749 / 57,507 | 598 / 1,208 |
| 47 | 276 | Revision 0 | 35 | 0 | 0 | 910 / 0 / 0 | 50 | 726 / 5,050 | 616 / 5,193 | 5 / 7 |
| 47 | 276 | Revision 1, witnessed | 35 | 287 | 5,084 | 945 / 15,714 / 5,531 | 5,134 | 128,099 / 300,141 | 110,285 / 294,920 | 2,296 / 7,682 |
| 47 | 276 | Revision 1, current | 35 | 184 | 3,561 | 945 / 14,958 / 3,679 | 3,611 | 80,174 / 197,062 | 79,481 / 185,339 | 1,551 / 6,542 |
| 1 | 92 | Revision 0 | 12 | 0 | 0 | 312 / 0 / 0 | 15 | 21 / 5,255 | 49 / 4,465 | 4 / 7 |
| 1 | 92 | Revision 1, witnessed | 12 | 101 | 608 | 324 / 4,320 / 665 | 623 | 31,720 / 79,718 | 38,463 / 78,558 | 739 / 2,670 |
| 1 | 92 | Revision 1, current | 12 | 79 | 519 | 324 / 4,158 / 576 | 534 | 29,378 / 63,896 | 33,546 / 62,980 | 669 / 1,336 |
| 1 | 276 | Revision 0 | 35 | 0 | 0 | 910 / 0 / 0 | 54 | 41 / 4,503 | 58 / 4,570 | 5 / 19 |
| 1 | 276 | Revision 1, witnessed | 35 | 318 | 5,595 | 945 / 15,768 / 6,235 | 5,649 | 122,038 / 331,453 | 117,119 / 360,592 | 2,009 / 6,534 |
| 1 | 276 | Revision 1, current | 35 | 214 | 4,533 | 945 / 15,336 / 5,173 | 4,587 | 118,194 / 232,620 | 117,868 / 265,531 | 2,146 / 6,293 |

On the witnessed input both versions handed 11,967 project candidates to assembly across the cuts and each made 12,105 verifier calls and 12,105 text reads, including hits. The range version inspected 13,153 posting entries and performed 40,338 boundary comparisons. On the current input both versions handed 9,187 candidates to assembly and each made 9,325 calls of each kind. The range version inspected 10,044 postings. The extra question lookups overlapped the ordinary project pool on these scripts. The separate fixture below measures candidates added by questions. The timed arms show no consistent assembly speedup. Taking every project block reaches the same project rows as the list and pays for its own index work. A second replay reproduced the row, posting, verifier and text counts at all sizes. Wall-clock measurements varied. At seed 47 and 276 periods, for example, the witnessed list and range medians were 128 and 110 ms in the table and 84 and 92 ms on repeat.

## Question-only candidates with intersected axes

A separate revision-zero fixture has one ordinary project fact and a witnessed residence and visit for each of 16, 48 or 128 synthetic residents. At each size, 24 questions alternate the two E59-T05 forms for asking where two people live. The reader sees the question text and all current claims resolved against the visible fold. Each of its two regions intersects the Text block, the named subject and the residence predicate. The broad place bound keeps the text witnesses. The subject and predicate bounds distinguish each home's source from other residents and from the same resident's visit.

The plain control independently filters the resolved rows and receives the same union that the range reader must produce. One fact is placed by the ordinary arm. Each widened arm places that fact and two question-only facts under the same 1,024-token budget and rechecks all three. All 144 question-only placements across the three sizes appear in byte-identical briefs. The fixture uses current, undated claims and gives both readers empty conflict, lasting and hit lists. Date bounds remain in the focused range tests. The assembly uses each fact's original E52-T02 proof.

Counts below sum over 24 samples per row. The list and range assembly timers follow the same boundaries as above. The selection timer measures a separate warm call to `ProjectRanges::select` after assembly. The flat assembly timer starts with its candidate union ready. It excludes the independent filter used to construct that union.

| Rows in table | Question ranges | Candidate rows per reader | Question-only rows placed | Interval lookups / comparisons / postings | Verifier calls and text reads, each | List median / p95 µs | Range median / p95 µs | Range build median / p95 µs | Warm selection median / p95 µs |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 33 | Off | 24 | 0 | 624 / 1,248 / 24 | 24 | 820 / 1,392 | 859 / 1,690 | 499 / 1,060 | 30 / 90 |
| 33 | On | 72 | 48 | 768 / 3,264 / 2,472 | 72 | 2,413 / 4,216 | 2,545 / 4,740 | 490 / 794 | 99 / 337 |
| 97 | Off | 24 | 0 | 624 / 1,248 / 24 | 24 | 638 / 764 | 669 / 790 | 1,413 / 1,459 | 29 / 30 |
| 97 | On | 72 | 48 | 768 / 3,552 / 7,080 | 72 | 1,803 / 2,080 | 2,000 / 2,265 | 1,424 / 1,452 | 166 / 175 |
| 257 | Off | 24 | 0 | 624 / 1,248 / 24 | 24 | 592 / 799 | 613 / 717 | 2,264 / 3,834 | 20 / 30 |
| 257 | On | 72 | 48 | 768 / 4,128 / 18,600 | 72 | 1,747 / 1,976 | 1,970 / 2,358 | 2,247 / 3,824 | 206 / 376 |

The question contributes two rows per probe at every size. The implementation still reads each constrained axis's slice before intersection. The broad Text block and residence slices explain why posting work grows with the table. These timings describe revision-zero selection and brief assembly under a controlled candidate supply.

## Limits and handoff

The replay measures the witnessed hook workload. It omits paste and card capture, the production eval's inter-probe use events, its idle batches and its original vault ids. Traits wrap actual vault reads at the reconstructed cuts. The comparison measures assembly and does not rescore the original mixed-history answer traces. The revision-one lists are fitted to these four scripts. No tokenizer, real-world latency trial or effect on recall follows from this comparison.

For E59-T07, pass the same checked rows and ordinary hits to both entries, using `RangeFact::project` for the ordinary pool. Apply plain-code question placement before making the optional range list. Use `ProjectRanges::select` to measure candidate retrieval separately, then hand the candidates to the common assembly checks. Report index build separately and bind each index to its fold and list revision. Where the comparison includes question-only rows, give the flat control the same candidate set. Keep the known-day resolution and conflict handling outside each layout.

Run from the repository root with the shared target settings for this phase.

```sh
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test brief --test brief_ranges
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test brief_ranges_measure -- --ignored --nocapture
# To time only the question-only fixture
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test brief_ranges_measure measure_question_only_rows_with_intersected_axes -- --ignored --nocapture
```
