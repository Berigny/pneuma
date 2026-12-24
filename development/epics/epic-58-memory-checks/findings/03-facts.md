# Finding 03 · A cited value needs its sentence and its history

The [fact cases](../../../../spikes/lasting-facts/tests/prompt_pairs/fact_support.rs) use the [prompt-pair harness](../../../../spikes/lasting-facts/tests/prompt_pairs.rs). Each test captures a scripted chat in a temporary vault. The vault verifies records, opens redacted text and erases a source. The fold supplies sequence numbers, taint and withdrawal. The spike supplies prompt grading and paired recall.

## What the cases expect

The test oracle accepts a single direct assertion in the script’s grammar, such as “From day 2, Robin visits Élan.” It checks the exact UTF-8 byte range and digest of the value in the captured reply, then checks the value’s position and the whole assertion against the proposed subject, predicate, value and day. A matching span can appear in a denial, a quotation attributed to someone else or a corrected statement. The oracle abstains on all three. A hit can still carry a readable, labelled quotation after its source is flagged.

For one question, where Robin visits, the oracle considers claims known by the requested log position and applicable on the requested day. The most recent applicable day wins when it has a single value. Capture order determines what was known at the first cut. With both updates known, day 6 gives Élan and day 7 gives Cove, in either capture order. Reversing the candidate list or replaying a fixed log preserves the answers at every tested cut.

The current fold and vault control disclosure even for earlier cuts. Withdrawal hides the sole source while its bytes still verify. Restore permits it again. Erasure leaves no readable blob, and the historical answer stays empty after rebuilding both indexes and the fold. These tests hold the synthetic proposals in memory across replay. E52-T02 and E52-T03 must still reproduce derived claims from sources and resolve them under their own rules. The grammar gives expected answers for these fixtures only.

## Before serving prompts

The graded middle prompt has an Established grade with its matching transcript. Replay from the log alone loses that witness, the prompt becomes Collapsed and a prompt-only query loses its answer. Supplying the same transcript again restores the result. The existing withdrawal case also shows that capture refuses a prompt withdrawal and the fold stops on a directly appended one. A product version needs logged witnesses and a withdrawable prompt whose removal reaches every dependent answer. [E52-T08 findings](../../epic-52-lasting-facts/tickets/E52-T08-prompt-pairs.md#result)

## Held-out comparison for E52-T07

Use the first evaluation’s seeds 1 and 47 to develop the candidates. Before scoring, freeze the candidate versions, token limit, cut points and answer key format. Reserve separate synthetic people, wording templates and correction histories for scoring. Keep every paraphrase, fork and repeated statement from one history on the same side of the split.

| Change tested alone | Hold fixed | Report on the same probes before and after |
|---|---|---|
| Ranking | Eligible records, query, limit and reader budget | Supported hits recovered at the limit, correct hits lost and irrelevant hits returned |
| Retention | Order, wording and access policy | Rare facts recovered at 3, 12 and 60 months, stale values and abstentions |
| Paraphrase proposals | Same facts, standing and exact results | Supported proposals on zero-overlap probes, wrong subjects or predicates, and false answers where abstention was required |

Compare ungraded and graded prompts with and without transcript copies, then run the combined candidates. For each arm, count eligible probes, gains and losses separately. Count removed content and unlabelled tainted content reaching the reader separately from rejected proposals. Replay the same cuts after withdrawal and erasure. Keep retrieval scores separate from any reader’s answer. [E52-T07](../../epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md) · [E47-T04](../../epic-47-assistant-eval/tickets/E47-T04-full-run.md)
