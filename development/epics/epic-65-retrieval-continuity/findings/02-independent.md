# A second author’s question set

The integration reviewer wrote [24 requests and reply options](../../../../spikes/assistant-eval/tests/same_name/independent.rs) separately from the parser author. The set was fixed before its first scoring run and was withheld from the parser author during the extension. The author knew the earlier roster format, two roles and two relations. This challenges wording transfer within that grammar. Real question frequency remains unknown.

Two people named Ren Dale led surveys at different desks on the same team. Two people named Nel Greve completed rollouts for different teams. All four had a checked answer, so its availability could not break a tie. The same 16 eligible requests repeat four answer records. Eight controls include unresolved names, negation, competing cues and a request beyond the read date.

| Grammar | Answered from words alone | Answered with one optional exchange | Neutral prompts offered | Controls with an identity or answer |
|---|---:|---:|---:|---:|
| E64 | 2/16 | 4/16 | 8 | 0/8 |
| E65 first pass | 3/16 | 6/16 | 8 | 0/8 |
| E65 extended | 3/16 | 7/16 | 8 | 0/8 |

The extension accepted one additional polite clarification. Every earlier hit remained correct. Eight offers on each arm include controls. The caller can ignore the question, and an uncertain or negated reply cannot fill the missing field. The test fixes the selected identities, answer sources and exact successful question numbers after routing.

Many requests combined a change of phrasing with a different sentence structure. For example, “I'm filing travel claims. Who employs the survey lead Ren Dale at the east desk?” was still unresolved. Some idioms such as “Who signs their paychecks?” also make a different relationship plausible. It is safer to request the intended relation than to assume an employer. A fixed grammar handles only a fraction of the ways someone can refer back to a person.

Keep [the parser author's panels](02-natural.md) separate. In particular, 9/11 on the first holdout does not estimate accuracy on this independent set. A useful next comparison would vary relation phrase, word order and added context separately while keeping both identifiers and answers out of the input.

```sh
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test same_name independent:: -- --nocapture
```
