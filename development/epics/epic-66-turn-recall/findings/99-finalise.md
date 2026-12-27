# Does checking each source once speed up a chat?

**It reduced the cost of multi-topic retrieval. There is no reliable full-chat speedup yet.** Keep this inside the spike. The best candidate for a further trial is a turn with several requests that touch the same records.

## Checks and measurements

The [trial record](../tickets/E66-T01-chat.md) pins [a1acbbd](https://github.com/Berigny/pneuma/commit/a1acbbdf5161fb1512a0e628e906dd6a5c5430fa). All 12 jobs passed in [CI 52067644061](https://github.com/Berigny/pneuma/actions/runs/52067644061). Each of the three named cases passed twice in the vectors report, SHA-256 `5c13615500d669e10d03d11ecc5ee8354ab332d5b779db8a4a49bf0af8f1e6b0`. The strict online evidence check verified the citations. The [review tests](../../../tools/test_epic66_review.py) remove the prerequisite and each review fact in turn, then apply a failed comparison, retest and review.

The harness compared the ordered lookup results, reasons, excerpts and source IDs at a single cut. Its eligibility and scope rules stay fixed. The same-ID test uses a controllable verifier to show that errors propagate and that a new read sees a different result even at the same log position. It cannot prove the vault stays immutable under a second writer.

A separate check over the four saved reports reconstructed the expected source turns, matched every quoted clause to the earlier prompt and its receipt, compared both readers' answers and IDs, and recomputed the timing summaries from the raw local samples. Turns 5, 6 and 10 saved one, four and two retrieval checks respectively. No other turn saved a check. These counts exclude verification during capture.

| Ten-turn run | Normal | Shared |
|---|---:|---:|
| Retrieval checks | 27 | 20 |
| Second local series, median read total | 15.01 ms | 13.10 ms |
| Second local series, median whole chat | 100.37 ms | 97.49 ms |
| Revised live run, read total | 3.10 ms | 2.95 ms |
| Revised live run, capture total | 23.89 ms | 26.92 ms |
| Revised live run, provider total | 3,064 ms | 3,307 ms |
| Revised live run, whole chat | 3,094 ms | 3,339 ms |

The [first manual run](https://github.com/Berigny/pneuma/actions/runs/52066881872) failed on the acknowledgements at turns 2 and 8 in both arms. [After separating statement and question operations](https://github.com/Berigny/pneuma/actions/runs/52067675659), both arms gave all ten expected answers, including five positive lookups, two abstentions and three acknowledgements. This was one run per message format. The comparison cannot establish a general provider effect. The revised live report's SHA-256 is `bbd7334bfb596fa78283d1ae96c78199fe6cd06e7f1d9e78cdc0e97e8f224c63`. The manual reports expire after seven days. The [local measurements](01-chat.md) and both API observations are separate from CI captures.

The second offline series favoured sharing for reads in 84/100 pairs and for the complete chat in 52/100. Even the four-topic turn, faster overall in 85/100 offline pairs, took 355 ms normally and 451 ms with sharing in the revised live run. Provider time dominates the live exchange. No timing threshold follows from this experiment.

## Next decisions

- **E15** should measure how often separate queries share eligible sources on long histories, then compare a single combined lookup with per-query and per-read verification. Account for the extra map on disjoint queries. Before adoption, prove an exclusive read boundary during withdrawal, erasure and external changes. Release verification results before any network wait.
- **E16** should keep attributed prior words distinct from current instructions. The trial uses a closed grammar and a synthetic speaker. The UI replays the filtered response and citations. Free-form interaction and account boundaries remain outside this comparison.
- **E47** should keep identical inputs, separate capture and response times, matched receipt checks and explicit silence controls. Evaluate mixed workloads with different sources and longer histories. The 200 prior rare-fact questions have no new score here.

No change to shipped behaviour or stored bytes follows. No owner decision is needed for further synthetic measurement.
