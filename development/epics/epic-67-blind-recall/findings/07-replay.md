# Development comparison · evidence before answering

**Retrieval succeeded much more often than the answer check.** Two authors without access to the reader, earlier scripts or each other's work wrote independent synthetic generators and froze separate inputs and keys. Each contributed five development histories per group, thirty each. The two sealed sets contain 663 and 662 additional histories respectively. The [frozen digests](../../../../spikes/blind-recall/frozen.json) identify each input and key independently. The authors used templates and generated distractors. Treat histories from the same author or template as related.

## Development results

Each reader saw the question and eligible history, with unavailable records reduced to position, day and status for the checker. No reader received the scoring key, task metadata or answer label. The scorer checked source spans and counted context exposure even when the checker withheld an answer. At 100 turns or more each arm could return 30 percent of the text and ID token count, capped at 4,096. The short-history limit was 4,096. The full cut was available for checking contradictions. The budget measures proposed context alone and omits that local computation, external prompts and any answering system. No outside service received a turn.

| Arm | Standard support in first 20 / 10 | Rare support in first 20 / 10 | Packed support / 20 | Obsolete material in pack / 10 | Mean savings on long histories |
|---|---:|---:|---:|---:|---:|
| Recent window | 2 | 0 | 6 | 5 | 70.3% |
| Markdown BM25 | 10 | 9 | 20 | 10 | 70.2% |
| Lexical proposals and raw checks | 10 | 9 | 19 | 9 | 93.0% |
| Same proposals and disposable view | 10 | 9 | 19 | 9 | 93.0% |
| Lexical and character features | 10 | 9 | 19 | 8 | 89.4% |
| Lexical with checked handoff only | 10 | 9 | 0 | 0 | 100% |

The unrestricted arms are diagnostic controls. A returned pack is what an answering system would see, even if the deterministic checker later rejects it. The guarded arm releases only citations after all four checks pass. **Every arm abstained on all sixty development questions.** This means 0/20 correct supported answers and 0/10 false answers on the explicit negatives. No arm returned a withdrawn or erased target on the ten challenges of each kind. All pack disclosures were cancelled values that remained live as historical text. The guarded arm's empty pack has no utility. Its perfect savings and absence of exposures give no basis for adoption.

The whole recent window and notes can fit more than twenty turns. The top twenty column measures candidates before packing. Keeping eligible source coverage separate from admissibility exposes the failure clearly. The checker recognises a small grammar of direct statements. A candidate that names the right project can still give the wrong role, date or kind of value. The local character sketch measures word-form similarity only. It does not measure a trained local encoder.

## Paired vault diagnostic

The first whole-question lookup gave 2/20 supporting turns. In an exploratory follow-up we tested whether common words were consuming the result limit. We counted the number of live turns containing each question word, kept original question order on ties and tried up to three of the least frequent matching terms, then just one. No hidden subject assignment or key reached selection. All three queries used the same immutable cut, fresh verification and the same paired reader. All 60 full-query position lists and packets matched the initial diagnostic.

| Query | Standard support / 10 | Rare support / 10 | Total packed / 20 | Obsolete material in pack / 10 |
|---|---:|---:|---:|---:|
| Whole question | 2 | 0 | 2 | 2 |
| Up to three selective words | 6 | 5 | 11 | 4 |
| One selective word | 1 | 4 | 5 | 2 |

Three terms recovered nine whole-question misses and lost none. Against the recent window they gained eight and lost three. The one-word approach recovered three sources that the three-word approach missed. Those differences merit testing a bounded union with independent checks for contradictions. The rise in obsolete material rules out feeding these results straight to an answering system. No arm packed an erased or withdrawn target. A checked receipt proves the source was captured. It cannot establish current authority.

The [vault probe](../../../../spikes/blind-recall/vault_probe.py) rebuilds each visible history as synthetic prompts with fixed acknowledgements, independently checks the captured transcript and only returns positions from the [experimental paired reader](../../../../spikes/assistant-eval/src/harness/chat/blind.rs). It does not reproduce original elapsed days, grade decay or deletion events. It measures source discovery at a single simulated cut. The separate [continuity tests](03-authority.md) use real changes to a throwaway vault. One attempted comparison stopped on a temporary vault I/O error and was discarded before scoring. The complete repeat ran in an isolated temporary directory. SHA-256 of the complete positions file is `00de02465b67bf16c903f8134e37772b741b816bb3938735736a5503183a4502`.

## Independent checks

The first development pass exposed obsolete context. The next pass counted the recent window before packing, kept wholly unavailable histories in the denominator, distinguished denials and dated claims, enforced both input splits and added the guarded arm. Two runs of the revised reader produced byte-identical predictions, receipts and aggregate reports. The local implementation digest is `bb0eead1ccc5fd190073823c4604c146bb351eddb4cda148576dd4c533ac1012`. This digest identifies the Python experiment only. A separate reviewer must check the CI pin for any milestone.

Keep milestone keys closed during development. Each reader writes new output and commits to the input, implementation and prediction hashes. The scoring process opens keys only after receipt checks. This process separation assumes a trusted local operator. The two authors and repeated templates limit statistical generalisation. The small development denominators cannot satisfy the milestone gates.

## Handoff

Extend checking to an explicit assertion with its speaker, subject, relationship, time, polarity and source span. Require the same checks for all competing assertions before any handoff. Test a real local proposer separately at E21. Keep the formal E29 comparison, independently labelled quote calibration, full-history answering control and repeated end-to-end provider trials open. No result here measures a person, a production chat or an installed model.

[Reproduction and input contract](../../../../spikes/blind-recall/README.md) · [Current-authority checks](03-authority.md) · [Checker limits](05-support.md) · [Scoring](06-score.md)
