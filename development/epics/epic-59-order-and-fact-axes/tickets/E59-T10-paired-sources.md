# E59-T10 · Pair a checked fact with the person's own words and the reply

## Record

```record
trace = "ticket-walk/0"
subject = "task:paired-sources"
context = "epic-59"
goal = "E59-T09 and the owner's answers of 2026-12-25 on sources, replacement and doubt. E59-T09 read the reply alone and took the reply's own words as a replacement, so its 817 of 1,046 is a ceiling. Build the three answers as plain code in the trial and measure what they cost and what they catch."
commit = "ff77dac5c35f7a95a8c38f856b599ccc700df026"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-59-10"
says = "A fact about the person rests on the person's own witnessed prompt and the reply that confirms the same relationship and value. It takes the weaker grade of the two and ends when either record is withdrawn, erased or tainted. Only the person's own opening words from a closed list replace an earlier statement, a value the dated rules decide stands as they decide it, and two plain statements are never ranked. A record that supports no fact replaces nothing, and puts a topic in doubt when it gives another value. Report recall, false answers, stale and closed disclosures and cost beside E59-T09's widest reader at the same log cuts, the answers the pairing costs by cause, and what the doubt mark catches and what it marks wrongly."
artifacts = [
  { path = "spikes/assistant-eval/src/harness/paired.rs", sha256 = "7eb59fe168989c58a2259bb01c1a2621f0850a9870a53bde5740db11d9535866" },
  { path = "spikes/assistant-eval/src/harness/trials.rs", sha256 = "e8f922c3c08f121ff7a887424119c814d189febece56ff6e3372442621ecd436" },
  { path = "spikes/lasting-facts/src/prompt_pairs.rs", sha256 = "49e424ffaeb0332549abf4f4db1efdd0b2f729f4f65b2187a209030b70037e27" },
  { path = "spikes/assistant-eval/tests/paired.rs", sha256 = "35838edacb3192fd22c1444d6f3f903dedbd309f19bc522241be021a2deb73ec" },
  { path = "spikes/assistant-eval/paired_report.py", sha256 = "6f771558231b99d2ae1a8a549723b524a66d7f3674865017f58705fe46fb087c" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/10-paired-sources.md", sha256 = "ad6878766991a5fb532684653f2caff6a5eee19dd458bae432dd280951fcd84f" }
]
checks = [
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test paired", by = "local" },
  { command = "python3 -I spikes/assistant-eval/paired_report.py", by = "local" }
]
captured = [
  { run = "51872994208", job = "vectors", test = "pneuma-assistant-eval::paired::a_listed_question_gets_paired_facts_or_nothing", report = "b488735cc5d8ef0a3ad98a0713bdaf33d63b7b19c78ce50766efbd7477970679" },
  { run = "51872994208", job = "vectors", test = "pneuma-assistant-eval::paired::the_readers_report_their_lists_and_what_the_pairing_cost", report = "b488735cc5d8ef0a3ad98a0713bdaf33d63b7b19c78ce50766efbd7477970679" },
  { run = "51872994208", job = "vectors", test = "pneuma-assistant-eval::paired::the_same_seed_gives_the_same_bytes_and_leaves_the_ordinary_lines_alone", report = "b488735cc5d8ef0a3ad98a0713bdaf33d63b7b19c78ce50766efbd7477970679" },
  { run = "51872994208", job = "vectors", test = "pneuma-assistant-eval::lib::harness::paired::tests::a_reply_pairs_only_with_the_persons_own_live_witnessed_words", report = "b488735cc5d8ef0a3ad98a0713bdaf33d63b7b19c78ce50766efbd7477970679" },
  { run = "51872994208", job = "vectors", test = "pneuma-assistant-eval::lib::harness::paired::tests::a_prompt_is_read_whole_or_not_at_all", report = "b488735cc5d8ef0a3ad98a0713bdaf33d63b7b19c78ce50766efbd7477970679" },
  { run = "51872994208", job = "vectors", test = "pneuma-assistant-eval::lib::harness::paired::tests::every_scripted_statement_is_one_wording_only", report = "b488735cc5d8ef0a3ad98a0713bdaf33d63b7b19c78ce50766efbd7477970679" },
  { run = "51872994208", job = "vectors", test = "pneuma-assistant-eval::lib::harness::paired::tests::the_lists_fit_the_revision", report = "b488735cc5d8ef0a3ad98a0713bdaf33d63b7b19c78ce50766efbd7477970679" }
]
```

## Summary

**Role** engineer. **Depends on** [E59-T09](E59-T09-stated-facts.md), [E59-T08](E59-T08-sources-decision.md).

**Origin** [E59-T09's trial](../findings/09-stated-facts.md) left three questions, and the owner answered them on 2026-12-25 ([decision](../../../../docs/decisions.md#sources-replacement-and-lasting-for-checked-facts)). A reply's confirmation supports no fact by itself. Only the person's own opening words replace. An unwitnessed record replaces nothing and can put a topic in doubt. The decision says the paired reading, the narrow replacement and the doubt mark are not built or measured. The owner asked for this ticket and its run on 2026-12-25.

This is a trial in the assistant-eval spike. It changes no stored byte, no shipped rule and no tool result. Similarity admits nothing. Every figure is an integer and every result can be made again from the log.

## Tasks

1. Write a closed list of the person's own wordings, one entry for each statement the script has the person make, and a closed list of the words the person opens a replacement with. Match a prompt whole. Keep the assistant's "Updated" and "Corrected" off the second list.
2. Pair each checked fact of E59-T09's reader with the prompt its reply names. The pair holds when the prompt is the person's, is live, has a transcript copy of its bytes, and states the same relationship and value. Read a prompt's standing and grade from the graded prompt index, which gains two read-only accessors. A reply with no pair gives no fact.
3. Fade the pair as one fact that rests on both records, under E59-T09's lasting list, so the weaker grade and either record's end take it out.
4. Take only the person's opening words as a replacement. Where the dated rules decide a value, serve what they decide. Leave two plain statements that differ undecided.
5. Keep each paste, card and unpaired reply that gives a value under the revision. None supports a fact. When one gives another value than the one served, mark the topic in doubt, and count separately the cases where that record is the later one.
6. Run two readers beside E59-T09's widest at the same log cuts: one that serves a doubted topic with its mark, and one that answers a doubted topic with nothing when the differing record is the later one.
7. Report against the first run's cohorts. Say what the lists were fitted to and which paths the script never exercises.

## Acceptance criteria

- [x] RULE-59-10. A fact about the person rests on the person's own witnessed prompt and the reply that confirms the same relationship and value. It takes the weaker grade of the two and ends when either record is withdrawn, erased or tainted. Only the person's own opening words from a closed list replace an earlier statement, a value the dated rules decide stands as they decide it, and two plain statements are never ranked. A record that supports no fact replaces nothing, and puts a topic in doubt when it gives another value. Report recall, false answers, stale and closed disclosures and cost beside E59-T09's widest reader at the same log cuts, the answers the pairing costs by cause, and what the doubt mark catches and what it marks wrongly.

## Verification

```sh
hence query explain ready-paired-sources development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --lib --test paired
python3 -I spikes/assistant-eval/paired_report.py DIR
```

Use the [ticket procedure](../../../INITIATION.md). Cite named cases from a passing CI run at the pin. Keep local measurements under `checks`.

## Result

Closed at `ff77dac`, where [CI run 51872994208](https://github.com/Berigny/pneuma/actions/runs/51872994208) passed every job on main, the macOS job included. The record cites the three history tests and the four unit tests from that run's `vectors` job. [Finding](../findings/10-paired-sources.md)

Four scripted histories, seeds 47 and 1 at 92 and 276 periods, run locally on a debug build and summed:

| Reader | Recall of 1,046 | Paraphrase of 521 | Rare after 3 months of 200 | False of 364 | Stale of 202 |
|---|---:|---:|---:|---:|---:|
| Vault | 351 | 81 | 0 | 213 | 14 |
| Window | 618 | 297 | 0 | 364 | 10 |
| Reply alone, replacement read from either side | 817 | 406 | 82 | 40 | 9 |
| Paired | 817 | 406 | 82 | 40 | 9 |
| Paired, a doubted topic withheld | 817 | 406 | 82 | 40 | 0 |

- **Pairing cost nothing here.** At every probe each fact asked about had its pair: 0 answers lost to a missing pair, to the weaker grade or to an undecided pair, and 0 gained.
- **Replacement read from the person's opening words** changed no answer. In the script the person's lead and the reply's always come together.
- **The doubt mark.** Read from any disputing record it falls on all 9 stale answers and on 97 of the 817 right ones. Read only from a record captured after the newest served one, it falls on the 9 stale answers and on no right one.

**Not shown.** The lists are fitted to the generator. No scripted reply confirms what the person did not say, no prompt is withdrawn or erased, and no paste brings an old chat in late, so the pairing's cost and the doubt mark's reach are floors. The figures are local runs; CI runs the smaller histories of `tests/paired.rs`.

**Open with the owner.** Whether the doubt mark may read the order of capture, whether a doubted topic is marked or withheld, and whether a retraction or erasure reaches the prompt as well as the reply.

**Reopen if** a history with an unprompted confirmation, a withdrawn prompt or a late paste shows a loss or a wrong mark, or if any pinned file changes. Hence 0.7.0 on the owner's Mac.
