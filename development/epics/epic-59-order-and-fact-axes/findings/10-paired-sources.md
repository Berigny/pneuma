# E59-T10 · What the owner's three answers cost and catch

**On the scripted histories the paired reading costs nothing, and the doubt mark removes every stale answer when it is tied to a later record. The script gives the pairing nothing hard to do, so the first result is a floor on its cost and no proof of what it would cost in real chats.** Resting each fact on the person's own witnessed prompt and the reply kept all 817 of 1,046 answers that [E59-T09](09-stated-facts.md)'s widest reader gave. Reading only the person's opening words as a replacement changed no answer. A mark from any disputing record fell on all 9 stale answers and on 97 of the 817 right ones. A mark from a later disputing record fell on the 9 stale answers and on no right one.

The [reader](../../../../spikes/assistant-eval/src/harness/paired.rs) changes no stored byte, shipped rule or tool result. It reads the log beside the vault and writes nothing. It builds the owner's [answers of 2026-12-25](../../../../docs/decisions.md#sources-replacement-and-lasting-for-checked-facts) as plain code in a trial.

## What was built

| Answer | How the trial reads it |
|---|---|
| Sources | A checked fact of E59-T09's reader stands only with a pair: the prompt its reply names is the person's, is live, has a transcript copy of its bytes, and states the same relationship and value under a closed list of the person's wordings. The pair fades as one fact that rests on both records, so the weaker grade and either record's end take it out. |
| Replacement | Only the person's opening words replace: “Update: ” and “Correction, I had it wrong before: ”. The assistant's “Updated” and “Corrected” are not on the list. Where the dated rules decide a value, that value is served. Two plain statements that differ stay undecided. |
| Doubt | A paste, a card or a reply with no pair supports no fact and replaces nothing. When one gives another value than the one served, the topic is in doubt. The trial counts the mark two ways: from any such record, and only from one captured after the newest record of the value served. |

Two readers ran beside E59-T09's widest at the same log cuts. `paired` serves a doubted topic with its mark. `paired-held` answers with nothing when a later record disputes the value.

## What was fitted, and what that leaves unmeasured

| List | What it holds | Where it came from |
|---|---|---|
| `assistant-eval-says/0` | 28 whole statements, two for each of the 14 predicates | The script's own two wordings for each thing the person says |
| `assistant-eval-replaces/0` | Two opening phrases | The script's own leads for a change and a correction |

Both lists were written from the generator, as E59-T09's were. Three things follow.

- **The pairing is never tested by a hard case.** In the script every confirming reply follows a prompt that states the same thing in a listed wording. At every probe, each fact asked about had its pair. No scripted reply confirms something the person did not say, so the trial shows no answer the pairing prevents. The unit tests cover each refusal: no prompt, an automated prompt, an erased or withdrawn one, one with no transcript copy, a question, and a different value.
- **The script never withdraws or erases a prompt.** A person's retraction or erasure names the reply records that stated the fact. The fact ends because the reply ends. The prompt that stated it stays live in the log. A rule that rests facts on prompts needs the person's act to reach both records before it ships.
- **A later disputing record is always right in the script.** A paste or a card states a value when the script's person holds it. No scripted paste brings an old chat in late. The later-record mark's clean result depends on that.

## Results

Four runs: seeds 47 and 1, at 92 and 276 periods. The baselines match the [first run](../../epic-47-assistant-eval/findings/01-first-run.md)'s hashes. These are local measurements on a debug build.

| Reader | Recall of 1,046 | Paraphrase of 521 | Rare after 3 months of 200 | False answers of 364 | Stale of 202 | Closed | Tokens |
|---|---:|---:|---:|---:|---:|---:|---:|
| Vault | 351 | 81 | 0 | 213 | 14 | 0 | 184,052 |
| Window | 618 | 297 | 0 | 364 | 10 | 45 | 1,401,525 |
| E59-T09's widest, reply alone | 817 | 406 | 82 | 40 | 9 | 0 | 95,541 |
| `paired` | 817 | 406 | 82 | 40 | 9 | 0 | 95,541 |
| `paired-held` | 817 | 406 | 82 | 40 | 0 | 0 | 94,590 |

The 40 false answers and the 24 tainted items are on the 94 questions outside the question list, where every reader here gives the vault's own answer.

### What the pairing cost

| Count over 1,316 placed probes | `paired` |
|---|---:|
| Prompts with a transcript copy | 3,536 |
| Confirming replies read | 843 |
| Asked facts with no pair, any reason | 0 |
| Probes the reply-only reader answers and the pair does not | 0 |
| of those, for the prompt's weaker grade | 0 |
| Probes only the pair answers | 0 |

### What the doubt mark caught

| Value served | Marked by any disputing record | Not marked | Marked by a later disputing record | Not marked |
|---|---:|---:|---:|---:|
| The right value, 817 | 97 | 720 | 0 | 817 |
| A stale value, 9 | 9 | 0 | 9 | 0 |

The 97 wrong marks from any record are older values: a paste or a card gave a value the person later changed on the witnessed path. Withholding on the later-record mark took stale answers from 9 to 0 and left recall at 817. It added no false answer.

## What the results show

1. **On this script the Sources answer is free.** It keeps E59-T09's ceiling and adds a second record every fact must survive. What it would cost where an assistant confirms a paraphrase, or a person states a fact in words no list holds, is not measured.
2. **The Replacement answer changes nothing here.** The person's lead and the assistant's lead always arrive together in the script.
3. **The doubt mark needs the order of capture to be useful.** From any record it marks 12% of right answers. From a later record it marks only the stale ones. The later-record form reads capture order, which the dated rules never do. It picks no value: the answer is the same value with a mark, or nothing.

## Questions for the owner

1. **May the doubt mark read the order of capture?** The decision says an unwitnessed record with a different value marks the topic in doubt. It does not say whether an older one counts. This trial favours counting only a later one. That reads capture order to mark or withhold, never to choose a value.
2. **Mark or withhold?** `paired` serves the value with a mark and leaves the 9 stale answers to the model's care. `paired-held` gives nothing on those 9 and loses no right answer here.
3. **Should a person's retraction or erasure reach the prompt as well as the reply?** Today it names the reply records only.

## Still open from E59-T09

The paired reader is silent on 490 placed probes, as the reply-only reader was. E59-T09 found 116 of its 220 silent answerable probes rested on a record at Thin, which the lasting list does not spare. How a fact stated once reaches a grade that keeps it is not answered here. The 55 probes E59-T09 left undecided are not traced here either.

## What would change this reading

A scripted reply that confirms what the person did not say, a prompt that is withdrawn or erased, a paste that brings an old chat in late, or a second scripted person. Any of these would test the pairing or the later-record mark where this script cannot.

## Reproduce

```sh
cargo build --manifest-path spikes/assistant-eval/Cargo.toml --locked
# for S in 47 1, P in 92 276
assistant-eval-harness --seed S --periods P --out DIR/off-S-P.jsonl
assistant-eval-harness --seed S --periods P --trace --prototype paired-sources --out DIR/trial-S-P.jsonl
python3 -I spikes/assistant-eval/paired_report.py DIR
```

The trial files' sha256 on this build: 47 at 92 `d21b523f157a0cc085d6f7a45821a33915a1315c163b1669f3a0ccfc96cc55ca`, 47 at 276 `a5e57b0f0f7898a83dee85566daba98e35669f57a8308cc86c92666f1cd8397a`, 1 at 92 `e85760c18aade109093e18fdd1bf0bbf7b0f99fc21211be8bba9b459f37e41c0`, 1 at 276 `e1714d07f9afbbb0070dbefb7f0346b09f4dd8f51fd1ec3741f61b7c9e89e750`.
