# E76 · What prevented a cited answer?

**Keep the experiment isolated.** Direct delivery improved from 18/32 to 31/32 on the earlier scripts but returned **0/20** on two new 92-turn projects. Every required hold survived. The new projects show a failure to distinguish ordinary conversation from a possible objection. Perfect withholding on a silent reader gives little assurance about safe delivery.

## Procedure

[Protocol](../../../../spikes/blind-recall/intent-continuity.md) at `739378b`, reader frozen at `864cfbb`, browser integration and scoring at `cfb1d38`. An independent author supplied two previously unseen histories. During repository scanning one reserved label was disclosed and replaced by the author before the reader freeze. No surrounding question, answer or script was read for development. The final script digest was `b89b35665db0a2efad1d9428479245529b089d71f8251ac6cdaca9cf49af1526`. The reader was unchanged after inspection.

The historical rerun preceded the new browser trials. For each new project a browser operated the existing page, switched providers, closed the stack after 46 turns and reopened it on the same temporary vault. The two sequences were A → B → C → A and B → C → A → B. Fresh model context on every call. The checked route supplied a literal with its verified source or withheld it. Only the shared visible transcript entered later controls. Previous assistant responses could never be cited. Four model calls per question produced 128 raw responses across 184 turns. The experiment used three distinct local CPU models with the E75 settings. C emitted a special-token classification warning. No call failed. Model order and wording vary together, so these results cannot rank models.

## Development cases

| Source | E75 | Earlier requests only | Plus current wording | Plus nested checks | Required holds |
|---|---:|---:|---:|---:|---:|
| Earlier E74 panels combined | 51/76 | 51/76 | 57/76 | 57/76 | 41/41 |
| E75 standard | 15/16 | 15/16 | 16/16 | 16/16 | 6/6 |
| E75 varied | 3/16 | 13/16 | 15/16 | 15/16 | 6/6 |
| New shadow play | 0/10 | 0/10 | 0/10 | 0/10 | 6/6 |
| New terrain gallery | 0/10 | 0/10 | 0/10 | 0/10 | 6/6 |

The old panels include 26 delayed probes. Supported citations increased from 20 to 22 there. On E75 the new rule can recognise a prior request for progress without settling what “where” means in a current question. Ten later answers reappear on the varied script. The three other gains across the two scripts are from interpreting current wording. The extra checks changed no outcome on these panels. A separate regression test shows why temporal scope still matters. An undated “what was” question after a correction would otherwise return the latest value. The checked interpretation holds. Other controls cover an explicit attribute binding, conflicting bindings, a component and its holder, role changes, denial, uncertainty, erasure and a withdrawal ending in a question.

## Independent chat results

| Route | Exact answers /20 | Format tolerant /20 | Holds /12 | Mean memory bytes | Median generation |
|---|---:|---:|---:|---:|---:|
| Direct cited display | 0 | — | 12 | — | — |
| Model with checked memory | 0 | 0 | 4 | 0 | 632 ms |
| Model with recent six pairs | 5 | 6 | 1 | 475 | 951 ms |
| Model with recent pairs and ordinary top six | 5 | 6 | 1 | 832 | 1,358 ms |
| Model with full history | 4 | 8 | 0 | 3,740 | 2,910 ms |

An exact generation is the trimmed value or explicit `UNKNOWN`. The secondary measure permits case, surrounding quotes and a final full stop. Prose refusals can fail the exact hold score. The checked model saw empty memory on all 32 probes. Its guesses were withheld. The reader alone decided what the page displayed. Across all four contexts on both uncertainty questions, some models repeated the very value the speaker had just questioned. Timings exclude model loading, browser work, context construction and capture.

- **No reading on 13 questions.** Five also had unrecognised source statements, including fields using “next” or “day”. The source parser reserves these terms for time. Adding a global exception would risk confusing a date or an earlier version with a current instruction.
- **Possible objection on seven more.** Each had a matching report, a usable interpretation and at least three unparsed statements that the relevance check held. In both projects the opening description of the activity already triggered caution. For example, in the shadow play the lamp stand material was explicitly Birch. The opening scene-setting statement and later directions were left unresolved. A better index cannot clear those objections.
- **Rare facts.** The four new single mentions had 56 or 77 intervening turns. Ordinary recall returned the keyed prompt in 14/20 answerable cases overall and 0/4 rare cases. Full history produced two exact rare answers. Direct display, the recent window and ordinary retrieval produced none. Retrieval and interpretation need different tests.

## Original longitudinal replay

The four [E59 paired-source](../../epic-59-order-and-fact-axes/findings/10-paired-sources.md) files matched the original SHA-256 hashes and their embedded person hashes. Both the ordinary vault and window remained at 0/200. The paired reader reproduced **82/200** across six of twelve targets, with 118 empty responses. The [same audit](../../epic-64-checked-retrieval/findings/03-rare-audit.md) attributes 82 hits to eligible faded reports. Four targets with weak, rolled-off support accounted for 83 misses. Two never-admitted pastes accounted for another 35. Each source was at least 23 four-day periods old. The 200 questions repeat 12 facts across runs. This reruns the historical graded readers. The chat reader has no authority to change those grades. The new wording scores cannot be added to the 82.

## What the four axes bought

The experiment separates the named subject and object, attribute, ordered place and role of each report. A correction contributes both support and challenge. Nested rule passes test the interpretation, with additional change checks on corrections. A scan and four posting lists must agree on all three ordered sets before the shared decision. The reader still checks the original evidence, conflicts and literal quote. The index cannot create an interpretation or supply a missing claim.

For the new browser questions with proposals the median number of parsed reports was 13. Median scan cost was 8.0 microseconds, compared with 13.4 for indexed lookup plus 23.5 to build the index. The harness timed both on the same cut. The median combined read and comparisons took 23.8 milliseconds. These are local measurements only.

A separate sensitivity check used 64 exact lookups per immutable synthetic set over 11 rounds, rotating lookup order. The three procedures agreed on ordered support and challenges. Values are median microseconds, with parsing and final rule checks excluded. The simple grouping uses a combined structural key and checks roles in the matched bucket.

| Reports | Scan | Four-axis query | Four-axis build | Simple query | Simple build | Four-axis queries to repay build vs scan |
|---:|---:|---:|---:|---:|---:|---:|
| 16 | 3.59 | 4.21 | 15 | 0.99 | 6 | Never |
| 96 | 12.28 | 5.55 | 75.7 | 0.98 | 32 | 12 |
| 512 | 60.45 | 11.29 | 425.4 | 1.11 | 173.5 | 9 |
| 2,048 | 247.34 | 31.47 | 1,678.9 | 1.45 | 972.8 | 8 |

Use the four roles to describe evidence and expose disagreement. Prefer simple grouping for repeated exact queries. The four posting lists have no measured advantage over that control. Partial scopes, joins across several subjects and incremental maintenance were outside this test.

## Next decision

Prioritise identifying the speech act and which claim, if any, a turn could change. Let a model propose the subject, property and scope from unfamiliar phrasing, then require an independently checked reading and cite the original utterance. Test minimal changes from scene descriptions to real objections. Keep a correction, uncertain statement or withdrawal active when scope cannot be proved. Seek fresh confirmation for missing historical support separately, without suggesting the old value or silently restoring it. Repeat on new independent projects before adoption.

The external local archive manifest has SHA-256 `74d58eb4821550c9890b1ee3b6633d12d150d3550a993a72d0f55f82dcd00ea8`. It covers 32 files including the four trials, ordinary controls, diagnostics, raw contexts and responses, review page and model digests. The project stores no local weights, real chats or credentials. These are local checks. No CI capture or independent closure review is claimed.
