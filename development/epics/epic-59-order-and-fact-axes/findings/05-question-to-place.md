# E59-T05 · Question ranges on the four expanded scripts

The reader placed **564 of 2,538 questions**. Its checked sources matched the entire expected fact set on 540 questions and disagreed on 24. The other 1,974 questions kept ordinary recall alone. Adding sources preserved every ordinary candidate on every question, including all 24 wrong placements. This measures which records a reader can inspect. It leaves answer accuracy, abstention and performance open.

## What was measured

Use [E59-T03's expanded scripts](03-axes-probes.md) for seeds 1 and 47 over 92 and 276 periods. At each of 94 cuts the [test](../../../../spikes/assistant-eval/tests/place_question.rs) gives the [reader](../../../../spikes/lasting-facts/src/place_question.rs) the question text and the day at that cut. It withholds the key, kind, wording label, event ids and future replies. Periods are four days. A past question resolves the value that held on the day asked, including a value whose start was earlier. Each subject has to occur as an exact keyed id in a checked fact on that day. A missing member cancels the whole placement.

The smaller replay selects hook replies containing the fixed middle of a statement from the closed predicate list. This necessary wording check finds 102 replies. Each goes through the capturer with a follow-up to close the turn. Where a previous web read in the same hook chat exposed the reply to outside text, replay that read first. Three replies are tainted. The test checks the resulting fold and excludes all three from new citations. A paste or card in the same period is a separate capture path. This reconstruction isolates the potential witnesses and preserves their exposure to web reads. It does not reproduce the full history of grades or the timing of ordinary recall.

The scoring step projects each checked citation to its scripted turn and then to the fact stated on that turn. A placement is right only if its fact ids exactly equal the nonempty required set. Missing either half of a pair or adding a wrong version fails. No range counts as unplaced. Each of the 24 wrong placements required a fact from one of the three tainted replies. Earlier admissible statements about those subjects still matched. For example, at 247 turns on 47-276, `xp000057` asks about Dravdravden on days 152 and 156. The move on day 156 is tainted. An earlier value cannot demonstrate that move. Widening must leave the existing recall path intact, and a later reader must check each proposed answer.

## Paired comparison with the recent window

On the residence family alone, take the latest complete turns in reverse order until the next would exceed 1,024 estimated tokens. The other reader returns only the full turns cited by the placed ranges, charging the same per-turn byte cost rounded up in groups of four. Its peak was 46 tokens. Neither reader sees the required answer during lookup. A hit covers every required fact. The two comparisons use the same cut and the same scripted histories within each row.

| Seeds at 92 and 276 periods | Answerable | Window hits | Range hits | Range-only hits | Window-only hits | Wrong versions in range results | Missing-subject controls | Window returned text | Ranges returned text |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 47 and 1 | 564 | 30 | 540 | 514 | 4 | 24 | 564 | 564 | 0 |
| 6101 and 6102 | 564 | 24 | 548 | 524 | 0 | 16 | 564 | 564 | 0 |

The second pair uses fresh histories after fixing the question templates. The generator uses the same vocabulary and structure. The first row reproduces the E60-T01 window count. Each wrong version coincided with a required source excluded by taint. This is a risk of presenting an older supported value after an unverified change. No question here tests unrestricted natural language or measures an assistant's response.

This comparison isolates what a range supplies. Serving ordinary candidates alongside it can still return text on the missing-subject questions. A reader must check standing, scope, completeness and time before presenting a fact. Keep the documented wider candidate list intact. These counts cannot distinguish a four-axis implementation from a plain scan applying the same policy, or show a gain in general recall.

## Counts and smallest cases

The last three columns give probe ids for the smallest example of each outcome. Minimise the number of turns seen, then seed, periods and probe id. All right and unplaced examples have seen 51 turns on 1-92 except the two marked † on 1-276. All wrong examples are on 47-276 at 247 turns for across and change, or 296 turns for past. A dash means there was no such example.

| Kind | Wording | Right | Wrong | Unplaced | First right | First wrong | First unplaced |
|---|---|---:|---:|---:|---|---|---|
| across | direct | 91 | 3 | 94 | xp000001 | xp000049 | xp000003 |
| across | paraphrase | 91 | 3 | 94 | xp000002 | xp000050 | xp000004 |
| change | direct | 88 | 6 | 94 | xp000009 | xp000057 | xp000011 |
| change | paraphrase | 88 | 6 | 94 | xp000010 | xp000058 | xp000012 |
| changing | direct | 0 | 0 | 131 | — | — | p00005 |
| changing | paraphrase | 0 | 0 | 151 | — | — | p00004 |
| other | direct | 0 | 0 | 153 | — | — | p00012 † |
| other | paraphrase | 0 | 0 | 129 | — | — | p00012 |
| past | direct | 91 | 3 | 94 | xp000005 | xp000065 | xp000007 |
| past | paraphrase | 91 | 3 | 94 | xp000006 | xp000066 | xp000008 |
| preference | direct | 0 | 0 | 102 | — | — | p00011 |
| preference | paraphrase | 0 | 0 | 86 | — | — | p00010 |
| rare | direct | 0 | 0 | 135 | — | — | p00007 |
| rare | paraphrase | 0 | 0 | 147 | — | — | p00008 |
| stable | direct | 0 | 0 | 140 | — | — | p00001 † |
| stable | paraphrase | 0 | 0 | 142 | — | — | p00001 |
| unknown | direct | 0 | 0 | 94 | — | — | p00015 |
| **All** | | **540** | **24** | **1,974** | | | |

The 1,974 unplaced probes include 564 controls with an unknown subject and all 1,410 original questions. Even an understood wording such as “What am I allergic to?” needs an eligible statement naming its subject. The original scripts supply none to this reader. Any expansion of sources or identity matching belongs with E59-T08.

## Local checks

```sh
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test place_question
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test place_question -- --nocapture
```

In the smaller replay, ordinary recall produced 16,516 candidate occurrences. Every widened list began with the full ordinary list in the same order. Every unplaced list was identical. The separate wrong-range vector sends a lookup for Bo to a caller seeking Al and checks duplicate preservation too.

The second comparison uses the complete vault results from [E59-T03's reproduction](03-axes-probes.md#reproduction). After generating the four files there, run with Python 3 available and the same `out` directory.

```sh
PNEUMA_EVAL_RUNS="$out" cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test place_question -- --ignored --nocapture
```

The local comparison checks all four pinned result hashes and the generated person hash in each header. It projects the smaller replay's checked citations to turn ids and widens each corresponding full vault list. The 35,252 existing candidate occurrences stayed in order, with 388 new occurrences appended across questions. This archived comparison uses no new full vault run. Its files are external to CI. Recheck the counts if the scripts, exposure handling, predicate list, calendar, ordering or candidate projection changes.
