# When would a follow-up interrupt someone?

The [frozen comparison](../../../../spikes/assistant-eval/reconfirm_report.py) reuses all four original E59-T10 histories. The paired reader answered 82 of the 200 old rare questions about 12 targets. The 118 remaining misses concern six targets. The earlier [audit](../../epic-64-checked-retrieval/findings/03-rare-audit.md) gives their standing.

For each synthetic person, the script considers all questions in order. It can see the exact words, current period and whether the paired result is empty. Six wordings happen to cover the three personal topics in this generator. Only after fixing the ask decisions does the scorer supply required facts, ages and controls. The test does not send a message or change the records.

| Hypothetical trigger on empty response | Asks | On silence controls | Before 23 periods of age | At least 23 periods old | Distinct answerable targets reached | Of these, reached when old |
|---|---:|---:|---:|---:|---:|---:|
| Every time | 182 | 47 | 17 | 118 | 6 | 6 |
| Once per topic | 12 | 11 | 1 | 0 | 1 | 0 |
| Once when a second wording appears | 10 | 7 | 3 | 0 | 3 | 0 |
| Allow another after 23 periods | 64 | 20 | 6 | 38 | 6 | 6 |
| Allow another after 92 periods | 20 | 11 | 1 | 8 | 5 | 4 |

These are opportunities, including repeated ones about the same fact. The last two rows ask on the first empty response and wait at least the stated number of four-day periods before trying again. The observations assume no response of any kind. They measure potential burden. A refusal cannot justify a later automatic retry. An ask on a silence control might reveal nothing and still be unwelcome.

Asking once consumed almost every opportunity before the answer existed. Repeating the ask every three months would reach all six old targets at the cost of 64 interruptions, including 20 on controls. Neither strategy demonstrates a safe gain in recall. The [live trial](03-reconfirm.md) instead uses an explicit invitation to ask, a neutral prompt and new evidence. None of the historical questions contains that invitation. Its assisted successes cannot be added to 82/200.

## Reproduce

Use the paired trials and corresponding person scripts listed in the [original audit](../../epic-64-checked-retrieval/findings/03-rare-audit.md#reproduce).

```sh
python3 -I spikes/assistant-eval/rare_audit.py DIR
python3 -I spikes/assistant-eval/reconfirm_report.py DIR
```
