# E59-T10 · Pair a checked fact with the person's own words and the reply

## Record

```record
trace = "ticket-walk/0"
subject = "task:paired-sources"
context = "epic-59"
goal = "E59-T09 and the owner's answers of 2026-12-25 on sources, replacement and doubt. E59-T09 read the reply alone and took the reply's own words as a replacement, so its 817 of 1,046 is a ceiling. Build the three answers as plain code in the trial and measure what they cost and what they catch."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-59-10"
says = "A fact about the person rests on the person's own witnessed prompt and the reply that confirms the same relationship and value. It takes the weaker grade of the two and ends when either record is withdrawn, erased or tainted. Only the person's own opening words from a closed list replace an earlier statement, a value the dated rules decide stands as they decide it, and two plain statements are never ranked. A record that supports no fact replaces nothing, and puts a topic in doubt when it gives another value. Report recall, false answers, stale and closed disclosures and cost beside E59-T09's widest reader at the same log cuts, the answers the pairing costs by cause, and what the doubt mark catches and what it marks wrongly."
artifacts = [
  { path = "spikes/assistant-eval/src/harness/paired.rs" },
  { path = "spikes/assistant-eval/src/harness/trials.rs" },
  { path = "spikes/lasting-facts/src/prompt_pairs.rs" },
  { path = "spikes/assistant-eval/tests/paired.rs" },
  { path = "spikes/assistant-eval/paired_report.py" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/10-paired-sources.md" }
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

- [ ] RULE-59-10. A fact about the person rests on the person's own witnessed prompt and the reply that confirms the same relationship and value. It takes the weaker grade of the two and ends when either record is withdrawn, erased or tainted. Only the person's own opening words from a closed list replace an earlier statement, a value the dated rules decide stands as they decide it, and two plain statements are never ranked. A record that supports no fact replaces nothing, and puts a topic in doubt when it gives another value. Report recall, false answers, stale and closed disclosures and cost beside E59-T09's widest reader at the same log cuts, the answers the pairing costs by cause, and what the doubt mark catches and what it marks wrongly.

## Verification

```sh
hence query explain ready-paired-sources development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --lib --test paired
python3 -I spikes/assistant-eval/paired_report.py DIR
```

Use the [ticket procedure](../../../INITIATION.md). Cite named cases from a passing CI run at the pin. Keep local measurements under `checks`.

## Result
