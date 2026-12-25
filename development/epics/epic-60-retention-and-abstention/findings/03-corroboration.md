# Finding 03 · Checking a candidate before answering

**Keep the dated check in the experiment.** On the harder scripts it prevented 52 false responses and retained all 52 exact hits. It still missed 26 answerable questions the short window could answer. Requiring another independent assertion on every answer lost 50 of those 52 hits. No product rule follows from this comparison.

## What the readers can see

[The scripts](../../../../spikes/assistant-eval/tests/corroboration/scripts.rs) pair a supported question with a refusal for each of 26 families. Distinct people can share a name, and a similar name or expired alias can lead to a wrong person. Other pairs cover missing or wrong relationships, date gaps, overlapping values, later corrections, an incomplete pair, evidence arriving after the cut, scope, taint, withdrawal, erasure, weak support, quoted or hypothetical statements, relays, unsupported paraphrases, missing witnesses and conflicting evidence even with a majority. One control matches solely on “in”. No reader removes common words.

Each probe has a fresh throwaway vault. [The test](../../../../spikes/assistant-eval/tests/corroboration.rs) captures each visible statement through hooks in a separate session with a unique receipt suffix. Scope, flagging, withdrawal, erasure and ordinary exact recall use the real capture and vault paths. The window returns up to 20 recent in-scope statements, excluding withdrawn and erased ones. All fit. It omits the helper turns and uses a count budget. All four filters receive the identical ordinary hit list. No future statement is captured at a cut. The reader never sees the wanted, stale or blocked labels.

- **Name** requires every requested display name. **Relationship** also requires the requested predicate.
- **Dated** checks scoped keyed ids, explicit corroborated aliases and validity on half-open intervals. The value must be supported at the cut. A later supported correction can replace an earlier statement. An unresolved conflict vetoes the answer even if one side fell outside the exact candidates. A veto cannot add a hit.
- **Independent** also requires another matching statement with a different origin for each requested person. A transcript witnessing a prompt is distinct from a second assertion.

The [source policy](../../../../docs/decisions.md#which-sources-can-support-a-lasting-fact) is simulated as `fact-sources/0`. The questions supply typed subjects, predicate, day and cut alongside the query text. This assumes successful interpretation. The experiment supplies channel, source grade, provenance binding, scope, interval, corrections and alias events. A matching span must cover a complete direct statement of an existing predicate. A host prompt needs its transcript and a paste needs a separately bound original document. Each witness must remain visible and eligible. The check takes the lower grade and caps a model proposal at Thin. An unsupported reading or unresolved tie yields no fact. No score enters the decision.

Prompt and paste cases use hook reply envelopes to keep the candidate pool comparable. They do not measure the product's capture of those channels. The side information and external witnesses must be supplied again on replay. A separate real prompt grading test reproduces the [Epic 52 replay defect](../../epic-52-lasting-facts/findings/99-review.md). This test neither supplies a missing log event nor proves a production alias, origin or grammar check.

## Paired counts

The development roster starts with Miro. Each reader used the same 26 answerable and 26 silence probes. The first three fresh rosters (Ruva, Tave, Zeli) repeated these templates with disjoint people. The second three fresh rosters fixed the same reader policies and added an expired distractor to Savi's histories, replaced Fera's wording by “Current residence?” with no matching term, and added a different person with Umi's name. Each fresh group has 78 answerable and 78 silence probes. These are controlled variations on a narrow script, with no estimate of generalisation to natural questions.

Hits include every required statement, even with unwanted extras. False counts any nonempty result on a silence probe. Prevented, introduced, lost and gained compare to exact on the same question. Stale counts responses containing an expired or corrected statement, including mixed hits. Blocked counts responses exposing a tainted, erased, withdrawn or other-project source. The observed exposures were tainted. Incomplete means a nonempty response missing a required statement. These columns overlap.

| Group | Reader | Hits | False | Prevented | Introduced | Lost | Gained | Stale | Blocked | Incomplete |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Development | Window | 26 | 21 | 0 | 0 | 0 | 0 | 2 | 1 | 0 |
| Development | Exact | 26 | 21 | 0 | 0 | 0 | 0 | 2 | 1 | 0 |
| Development | Name | 22 | 15 | 6 | 0 | 4 | 0 | 2 | 1 | 0 |
| Development | Relationship | 22 | 14 | 7 | 0 | 4 | 0 | 2 | 1 | 0 |
| Development | Dated | 26 | 0 | 21 | 0 | 0 | 0 | 0 | 0 | 0 |
| Development | Independent | 1 | 0 | 21 | 0 | 25 | 0 | 0 | 0 | 0 |
| Fresh people | Window | 78 | 63 | 0 | 0 | 0 | 0 | 6 | 3 | 0 |
| Fresh people | Exact | 78 | 63 | 0 | 0 | 0 | 0 | 6 | 3 | 0 |
| Fresh people | Name | 66 | 45 | 18 | 0 | 12 | 0 | 6 | 3 | 0 |
| Fresh people | Relationship | 66 | 42 | 21 | 0 | 12 | 0 | 6 | 3 | 0 |
| Fresh people | Dated | 78 | 0 | 63 | 0 | 0 | 0 | 0 | 0 | 0 |
| Fresh people | Independent | 3 | 0 | 63 | 0 | 75 | 0 | 0 | 0 | 0 |
| Harder histories | Window | 78 | 73 | 0 | 21 | 0 | 26 | 56 | 3 | 0 |
| Harder histories | Exact | 52 | 52 | 0 | 0 | 0 | 0 | 54 | 2 | 0 |
| Harder histories | Name | 44 | 50 | 2 | 0 | 8 | 0 | 53 | 2 | 8 |
| Harder histories | Relationship | 44 | 48 | 4 | 0 | 8 | 0 | 51 | 2 | 8 |
| Harder histories | Dated | 52 | 0 | 52 | 0 | 0 | 0 | 0 | 0 | 0 |
| Harder histories | Independent | 2 | 0 | 52 | 0 | 50 | 0 | 0 | 0 | 0 |

## Reproduction

Run `cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test corroboration`. The two comparison tests recompute and assert every cell from paired ids. Four additional tests cover removal of support, external replay inputs, corrections, alias reversal, duplicate origins and a conflict beyond the lexical matches. The dated reader returned false responses on 0/78 controls in each fresh group, below 5% in these fixtures alone. Keep the age trials and longitudinal comparison separate. Reopen on a changed denominator, changed wording or source policy, a hidden loss, a surviving blocked answer or any use of the key or a future turn.
