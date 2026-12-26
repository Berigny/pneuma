# Finding 03 · Withholding outside the question list

On fresh synthetic histories, the guarded route prevented 28 false responses on 28 silence controls and withheld six tainted items. It kept all 20 answerable probes with agreement and withheld all six answerable probes with unresolved disagreement. Overall recall was 20/26, below the trial's 80% target.

## Live comparison

Two throwaway vaults each hold two people with the same given name. The test captures new statements through hooks and brings in older material through the paste path after the first read. Ordinary recall and the guarded reader use the same cut. The guard reads the question, ordinary candidate IDs and verified, in-scope text visible at that cut, including eligible disagreements outside the candidate list. The scorer gets the wanted and stale IDs after both answers are selected. [Live comparison](../../../../spikes/assistant-eval/tests/silence.rs)

The guard requires a complete two-word name and an unambiguous current home or work question in its experimental wordings. It must find agreement among the visible current assertions and an ordinary candidate supported by the person's matching, witnessed prompt. Tainted, erased and withdrawn replies are excluded from consideration. A missing or closed prompt ends its paired support. A late, explicitly historical import leaves the current answer intact. An unqualified import or a contrary reply can block a value. Even a witnessed correction leaves the guard silent while conflicting current assertions are visible. The original answer returns when the differing reply is withdrawn.

| Reader | Hits of 26 | Wrong positive responses | Positive responses with extra items | False of 28 controls | Stale probes | Closed probes | Tainted probes | Tainted items | Distinct wanted sources hit of 8 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Ordinary recall | 26 | 0 | 26 | 28 | 2 | 0 | 6 | 6 | 8 |
| Guarded fallback | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 6 |

A wrong positive response is nonempty and lacks the required source. Stale and tainted items count even alongside a hit. Distinct sources are counted once across repeated phrasings. The six paired losses are two each for an unqualified late import, an unwitnessed correction and an agreed prompt/reply pair that still conflicts with an earlier current value. The 0/28 false rate is below 5% on these fixtures. The test `erasing_a_supporting_prompt_ends_the_pair` checks a separate cut where ordinary recall still finds the reply after erasing its supporting prompt.

These are narrow, authored wordings. The live trial uses four invented subjects with distinct full names, one project per vault, and witnessed prompt copies supplied at capture as test inputs. It exercises arrival order and an explicit past statement. General entity resolution, date interpretation, long-term retention and live context cost remain unmeasured here.

## Offline projection on the original histories

The report checks the plain input against the trial's recorded SHA-256 and byte count, then joins each question and each ordinary traced hit to its visible cut. It reuses the recorded scores for listed questions. Presence of a `paired-held` pairing row supplies the original list's placement, which the harness emits from the question text before scoring. The projection retains that reader's listed results and withholds the ordinary fallback outside its list. It reads the keys and scored rows after forming those decisions. This measures the cost of replacing fallback with silence on the original cohort. The fresh holdouts exercise the text-and-source guard live. [Offline report](../../../../spikes/assistant-eval/silence_report.py)

| Reader | Hits of 1,046 | Wrong positive responses | False of 364 controls | Stale probes | Closed probes | Tainted probes | Tainted items | Estimated tokens |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Paired with ordinary fallback | 817 | 0 | 40 | 0 | 0 | 24 | 41 | 94,590 |
| Paired with withholding outside the list | 817 | 0 | 0 | 0 | 0 | 0 | 0 | 86,761 |

All 94 out-of-list probes are silence controls. Ordinary fallback gave a false response on 40 of those 94, and all 270 listed silence controls were already empty. Withholding therefore removes all 40 false responses and preserves all 817 hits. The older finding's count of 24 is the number of probes returning at least one tainted item. Summing the item count on those probes gives 41 exposures. The paired baseline already withholds on later disagreement for listed questions. All four trial hashes match the earlier finding. [E59-T10](../../epic-59-order-and-fact-axes/findings/10-paired-sources.md)

## Reproduce

```sh
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test silence -- --nocapture
python3 -I spikes/assistant-eval/silence_report.py DIR
```

The report expects `trial-S-P.jsonl` from `assistant-eval-harness --seed S --periods P --trace --prototype paired-sources` and the matching `plain-S-P.jsonl` from `assistant-eval-person --seed S --periods P`, for seeds 47 and 1 at 92 and 276 periods. It prints both input hashes per run.
