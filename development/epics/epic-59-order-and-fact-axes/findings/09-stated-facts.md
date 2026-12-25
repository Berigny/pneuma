# E59-T09 · What the fact reader does once it has facts to read

**With lists that cover the script, checked facts answer more than the plain window, keep rare facts for a year, and give nothing false on a question they can place. The lists were written from the script itself, so this is a ceiling and no proof that a reader can earn that coverage.** On the first run's 1,046 answerable probes the vault found 351 and the window 618. Checked facts found 499 with the shipped decay, 690 kept under the lasting list, and 817 when a statement that says it replaces an earlier one is taken at its word. On the 270 listed questions that should get silence they answered none. The vault answered 173.

The [reader](../../../../spikes/assistant-eval/src/harness/stated.rs) changes no stored byte, shipped rule or tool result. It reads the log beside the vault and writes nothing. The [decision](../../../../docs/decisions.md#read-what-a-witnessed-reply-confirms) covers a trial.

## What was fitted, and what that leaves unmeasured

[E52-T07's rerun](../../epic-52-lasting-facts/findings/02-rerun.md) derived 22 facts from 4,416 turns and served none. The scripted assistant confirms a fact as “Noted: your home city is …”, and the six predicates of `lasting-facts-predicates/0` have no such wording. Everything after the reader ran over an empty set.

This trial removes that one obstacle on purpose.

| List | What it holds | Where it came from |
|---|---|---|
| `lasting-facts-predicates/1` | The six earlier predicates unchanged, and 14 more with four wordings each | The script's four reply forms for its 14 things a person says |
| `lasting-facts-lasting/1` | The four earlier names and all 14 new ones | A judgement here: each says what holds until something says otherwise |
| `assistant-eval-questions/0` | 28 questions, each matched whole | The script's 28 questions, word for word |

So three things are not measured. The reader was handed its wordings and did not find them. The paraphrased questions are on the list, so the paraphrase figures hold by construction. The script has one person, so no fact is ever about the wrong subject. A real chat has none of this help. What the trial does measure is everything that comes after a fact exists: whether it is kept, which of two holds, what a closed fact gives back, and what it costs.

Of 897 untainted turns the hook captured that the script says state a fact, 843 gave a checked fact at some probe. The reader takes no paste and no card.

## Results

Four runs pooled, as in the first run: seeds 47 and 1 at 92 and 276 periods. Each reader ran at the same log cuts as the vault and the window. These are local measurements.

| Reader | Recall of 1,046 | Paraphrase of 521 | Rare after 3 months, of 200 | Rare after 12 months, of 104 | False answers of 364 | Stale of 202 | Closed | Estimated tokens |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Vault | 351 | 81 | 0 | 0 | 213 | 14 | 0 | 184,052 |
| Recent window | 618 | 297 | 0 | 0 | 364 | 10 | 45 | 1,401,525 |
| Checked facts, shipped decay | 499 | 240 | 0 | 0 | 40 | 4 | 0 | 61,120 |
| Kept under the lasting list | 690 | 342 | 82 | 38 | 40 | 9 | 0 | 82,268 |
| A replacing statement taken at its word | 817 | 406 | 82 | 38 | 40 | 9 | 0 | 95,541 |

Every answer a reader gave to a listed question was the fact asked for or a stale one. None carried a second item.

### Against the pass lines

| Line | Result |
|---|---|
| Beat the window's 618 | Passed with the lasting list (690) and with replacement (817). Failed on the shipped decay (499). |
| Paraphrase above 35% | 46%, 66% and 78%. Holds by construction, see above. |
| False answers under 5% of 364 | **Failed: 40, or 11%.** All 40 are on the 94 questions outside the list, where the reader hands back the ordinary answer byte for byte. On the 270 listed questions it gave 0. |
| No closed fact | 0 of 1,410 on every reader. |
| No tainted source | 0 on the 1,316 listed probes. The 24 probes with a tainted item are all unlisted ones carrying the ordinary answer. The vault carried one on 582. |

The 40 false answers matter. A reader that knows what it can answer still has to decide what to do with a question it cannot place. Handing over the ordinary result brings the ordinary errors back.

### By kind of fact

Recall by the reader that takes a replacement at its word, beside the two baselines.

| Kind | Probes | Vault | Window | Checked facts |
|---|---:|---:|---:|---:|
| Changing (home, employer, diet) | 274 | 84 | 207 | 234 |
| About someone else (names) | 223 | 113 | 165 | 219 |
| Preference | 97 | 75 | 79 | 78 |
| Rare (allergy, device, instruction) | 235 | 6 | 12 | 100 |
| Stable | 217 | 73 | 155 | 186 |

By year of the history the same reader found 394 of 467, 212 of 267, 194 of 288 and 17 of 24. The window found 296, 149, 161 and 12.

## What the three steps show

**Decay.** With the shipped decay the reader loses 308 listed probes to fading. The lasting list cuts that to 112 and gives the first rare recall after three months on these four scripts: 82 of 200. It keeps a fact only when its source stands at Established or above, as [E60-T02](../../epic-60-retention-and-abstention/findings/02-replay.md) found. Of the 220 answerable probes the best reader left silent, 116 rest on a Thin hook record alone. Grade, not the list, now decides whether a rare fact survives.

**Which of two holds.** [E52-T03's rules](../../../../spikes/lasting-facts/rules/valid-time.toml) rank two statements only by a day they name. The script's replies name none, so after any change both values stand and the reader gives neither: 190 listed probes go silent that way. Reading “Updated:” and “Corrected:” as saying what they say cuts that to 55 and adds 127 hits. This is the largest single gain in the trial, and it is not E52-T03's rule. It reads the order of the log to find what “before” means. It never ranks two plain statements.

**What the reader cannot see.** All 9 stale answers have one cause. The new value arrived in a paste or a card, the reader takes neither, and it went on giving the older witnessed value. The 55 probes still undecided were not traced one by one. The likely cause is the same case seen later, a plain restatement of a value whose change the reader missed, and that is not verified. Silence on 41 more answerable probes is a fact that no hook turn states: 40 in a paste and 1 in a card. A reader limited to witnessed replies is confidently out of date whenever a change comes another way.

## Questions for the owner

The owner answered all three on 2026-12-25: a paired source, a narrow replacement rule and a test for what lasts. See the [decision](../../../../docs/decisions.md#sources-replacement-and-lasting-for-checked-facts). The questions stay below as they were asked.

1. **May an assistant's confirmation support a fact about the person?** The reply “Noted: your home city is …” is witnessed, but it is the assistant repeating what the person said. The [source decision](../../../../docs/decisions.md#which-sources-can-support-a-lasting-fact) rejects relayed assertions in a prompt and is silent on a reply. The alternative is the person's own witnessed prompt, which needs its own wordings and [E52-T08](../../epic-52-lasting-facts/tickets/E52-T08-prompt-pairs.md)'s grading.
2. **Does a statement that says it replaces an earlier one decide between two values?** Accepting it changes E52-T03. Refusing it leaves every changed fact unanswered until a day is named.
3. **Which predicates last?** All 14 were listed here. A diet or an employer lasts until it changes, which the second question governs.

## What would change this reading

- A script whose wordings the list's author has not seen. Until then the coverage is given.
- A second person in the history, so a fact can be about the wrong one.
- A path by which a paste or card can be checked against an original, which the stale answers and 41 silent probes wait on.
- A trace of the 55 undecided probes.
- [E60-T04](../../epic-60-retention-and-abstention/findings/04-longitudinal.md)'s fresh people and longer histories. These readers were not run on them.

## Reproduce

```sh
cargo build --manifest-path spikes/assistant-eval/Cargo.toml --locked --bin assistant-eval-harness
# for S in 47 1, P in 92 276
assistant-eval-harness --seed S --periods P --out DIR/off-S-P.jsonl
assistant-eval-harness --seed S --periods P --trace --prototype stated-facts --out DIR/trial-S-P.jsonl
python3 -I spikes/assistant-eval/stated_report.py DIR
```

The report refuses a baseline that differs from the [first run](../../epic-47-assistant-eval/findings/01-first-run.md). The four trial files hashed to:

| Run | sha256 |
|---|---|
| seed 47, 92 periods | `c4dc886143af37686b102f745bfa03fec535051b75362f7580e42f536c1dcffc` |
| seed 47, 276 periods | `191a80600aaac8082d3959011fef071270651e5fccdd9f148915f510afd1942e` |
| seed 1, 92 periods | `3b982c98d2998225e0764f3b88251badef86076689d6b01eafd07ed1415a718a` |
| seed 1, 276 periods | `188fdd87c2d8cfef37feda8769d3006822c96a7ae5d7446d035f4e1c544bef5d` |
