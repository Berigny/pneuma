# Which of the original rare facts can a better lookup recover?

The [historical audit](../../../../spikes/assistant-eval/rare_audit.py) joins the original synthetic scripts, scoring keys, ordinary traces and paired results at the same probe. It checks all four [E59-T10 trial hashes](../../epic-59-order-and-fact-axes/findings/10-paired-sources.md) and their embedded script hashes. Each counted question required one rare fact at least 23 four-day periods old. A target here is a fact within a specific run. The 12 targets differ from the 12 new subjects in E63.

| One source at the cut | Targets | Probes | Prompt match only | Neither side matched | Matched reply | Paired hits |
|---|---:|---:|---:|---:|---:|---:|
| Established hook, faded | 6 | 82 | 12 | 2 | 68 | 82 |
| Thin hook, rolled off | 4 | 83 | 37 | 11 | 35 | 0 |
| Collapsed paste, never admitted | 2 | 35 | 0 | 0 | 35 | 0 |

The ordinary vault and window each missed all 200. The paired reader returned nothing on all 118 remaining misses. [E60](../../epic-60-retention-and-abstention/findings/01-diagnosis.md) grouped ordinary misses by the first lexical obstacle. Looking at standing even when words did not match accounts for 14 further faded and 48 further rolled-off probes. Better placement alone cannot provide eligible support for these six missing targets.

## An optional new statement

[The fresh-report test](../../../../spikes/assistant-eval/tests/rare_retention.rs) constructs six separate histories matching the missing targets' topic counts, age at first miss and paths. It uses new synthetic words and a loaned device for the freshness test. These are controlled alternatives. No historical scores change.

The query selects the topic. Only missing support offers a neutral question, without any old value. The script supplies the person's next words. Both halves of a new eligible report must check. The reader may cite only the new pair and label it with the speaker and period. Each condition below has six histories.

- After a fresh witnessed restatement with the same value, 6/6 gave an attributed report even after displacement from the recent window. None qualified as independent agreement. Replay reproduced the reports. Both loan reports expired 23 periods later.
- A refusal, another paste and another Thin pair in succession left all six silent at each cut. An inconsistent new statement on a separate branch left all six in dispute. Erasing the fresh prompt and replaying left no eligible answers on any of the six.

This measures what happens **if** a person supplies evidence. It gives no estimate of willingness to answer, medical reliability or permission to act. Score this as assisted acquisition, separately from unattended recall. See [the challenge after erasure](03-rare-retention.md) before using even dated reports to infer current requests.

## Reproduce

Generate the paired trials as in E59-T10 and matching `plain-S-P.jsonl` with the person generator using `assistant-eval-person --seed S --periods P --out DIR/plain-S-P.jsonl`. Then run

```sh
python3 -I spikes/assistant-eval/rare_audit.py DIR
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_retention fresh_reports
```
