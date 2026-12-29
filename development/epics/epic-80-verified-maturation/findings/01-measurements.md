# Verified use and property-level decisions

Keep direct cited delivery. The most reliable signal for choosing evidence here was a checked subject, property, place and valid correction history. Increasing the size of a local provider did not establish that it could decide when to answer. No automatic routing or change to the default chat follows from this experiment.

## Persisted observations

In a throwaway application vault a scripted client supplied a prior exchange, a project setting changed off and on, a matching displayed copy and the next human prompt. Each later session used the real bridge, read the source and captured its reply. The vault was closed and opened again before each inspection. Intact stayed at six. The existing rule engine computed the following counts from the persisted evidence.

| Point of inspection | Linked | Constraint | Adaptation | Score | New check events in total |
| --- | ---: | ---: | ---: | ---: | ---: |
| Source after next prompt | 3 | 1 | 2 | 120 | 0 |
| First quoting session | 4 | 2 | 3 | 120 | 2 |
| Second quoting session | 5 | 3 | 4 | 192 | 4 |
| Third quoting session | 6 | 4 | 5 | 336 | 6 |
| Fourth session with a now common quote | 6 | 4 | 5 | 336 | 6 |

The repeated-session control used two quotes from one session and a separate id citation. Both quoting replies had observations. The source gained one quoting session and one link for the id, ending at 5, 2, 3 and 120. A wrong, stale, consumed or forged receipt gave no credit. A returned prompt blocked an ambiguous quotation. A second project in the same vault was excluded before opening the body. Changed bytes, a duplicate, a withdrawn or erased source and a tainted citing session failed the local controls.

A second fixture used the actual chat server and bridge over loopback with an offline provider. Its reply gained citation evidence with three links and one constraint, zero adaptation and score zero. Ordinary chat lacks the extra display, setting and next-prompt observations of the first fixture. Supplying these automatically would invent evidence. A quote demonstrates a match against observed returns. The experiment cannot infer which prompt path caused the reply.

The [state contract](../../../../docs/contracts/state.md) reading 55 still defers reconsideration of historical uses when a later flag or clearance arrives. A session key also starts afresh after process exit. Both limit the interpretation of persisted scores. Keep this opt-in pending a recount design, stable session continuity, efficient scope verification and broader independent tests.

## Independent wording

The development set from E79 rose from 11 to 24 of 24 positives and kept eight of eight required holds. The new author supplied 64 separate cases, split evenly between calibration and evaluation. Half the evaluation positives were visual. No target or domain key went to a provider. The earlier reader scored 4 of 24 on the new evaluation. The first frozen version scored 15 of 24, with eight of eight holds. A separate reviewer found two risks outside the panel. A mixed-project vault could return another project's body. A known name or location could be incidental to a question about a different one. We added the scope filter before disclosure, conservative participant and location checks, and targeted regressions. The reviewer rechecked the specific examples. This is a limited pre-integration review.

The table shows the **post-review replay** on those same questions. It is a second look at the evaluation set. The additional scope guards withheld three correct positives. The reader gave the same decision and original source across all three presentation orders for every case.

| Task | Earlier reader | Reviewed reader | Required holds |
| --- | ---: | ---: | ---: |
| Capture | 2/6 | 3/6 | 2/2 |
| Interpretation | 0/6 | 1/6 | 2/2 |
| Correction | 1/6 | 3/6 | 2/2 |
| Retrieval | 1/6 | 5/6 | 2/2 |
| Total | 4/24 | 12/24 | 8/8 |

The reader resolved 9/12 visual, 1/2 wording, 1/2 sound, 1/3 measurement, 0/2 motion and 0/3 action cases. Unfamiliar descriptions of actions and properties, questions containing alternatives, and unclear participant roles remain particularly difficult. The small synthetic set cannot establish safety on unrestricted language. The next useful test would distinguish a question about what a word means from a live choice between conflicting values.

## Source-only suggestions

Four local providers each answered 32 calibration requests and three presentations of each of the 32 evaluation questions. All 512 responses were retained separately. Correct means choosing the exact original source or explicitly abstaining where required. Invalid text never counts as abstention. The reader uses no proposal to release an otherwise withheld answer. The agreement column counts checked positive answers that also received the same proposal. Each of the 96 attempts per provider belongs to one of 32 questions.

| Provider | Exact / 96 | Positives / 72 | Holds / 24 | Invalid | Agreed | Correct in all orders / 32 | Median ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| B | 9 | 9 | 0 | 17 | 4 | 2 | 1,560 |
| D | 40 | 39 | 1 | 25 | 18 | 9 | 1,464 |
| E | 17 | 14 | 3 | 0 | 8 | 3 | 2,245 |
| F | 38 | 37 | 1 | 8 | 20 | 6 | 2,464 |

| Job | B / 24 | D / 24 | E / 24 | F / 24 |
| --- | ---: | ---: | ---: | ---: |
| Capture | 4 | 10 | 4 | 8 |
| Interpretation | 1 | 11 | 1 | 5 |
| Correction | 0 | 18 | 0 | 16 |
| Retrieval | 4 | 1 | 12 | 9 |

Choosing the first line every time would score 13/96. E picked it 90 times. B, D, E and F changed their mapped choice or response validity on 22, 16, 27 and 23 of 32 questions respectively. Repetition measures order sensitivity, with no allowance for generation variability. The models range from about 0.36 to 3 billion parameters. F used heavier quantisation. D and F reported a control token type override. The short format, CPU contention and different runtimes limit comparisons. No hosted model was tested. Timing includes generation only.

## Parallel questions and reproduction

The [suggested corpus](https://github.com/ivandustin/bible) has word rows keyed by chapter and verse in different Greek and Hebrew collections. The repository does not identify a licence for reuse or supply aligned translations of the same passages. The local experiment used no passages. It exercised 48 controlled English, Greek and Hebrew requests across eight synthetic addresses, each paired with the wrong suggested source. It distinguished visual colour from label text, withheld conflicts and refused missing addresses and unmatched forms. This checks controlled request patterns against the same synthetic records. It does not test open-ended cross-language retrieval.

See the [protocol](../../../../spikes/blind-recall/verified-maturation.md). The external E80-use archive holds the first reader, post-review replay, frame and response records, per-provider histories, runtime hashes and interactive review. The 531-file manifest has SHA-256 `79e7e2cc732abe94de0f655feb8ec50921082f72b9beb7a035de2805963c0a85`. The three temporary weight files were released after generation. All measurements here are local checks. The previous push to main predates E80. Leave records unpinned until CI evidence and final review are available.
