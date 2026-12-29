# Domain and provider performance

Keep direct cited delivery and independent checks. A text prompt about the colour of a label belongs in the visual property lookup. A prompt about the text on that same label belongs in the wording lookup. The original capture mode stays Text in both cases. Test admission against the actual scoped source and its history. The record score never determines the answer.

## Independent comparison

A separate author supplied 64 synthetic tasks with distinct calibration and evaluation settings. Each split includes six positives and two required holds for each job. The trial used six domains and fourteen explicit, disjoint properties in this catalogue. Real subjects can have several such properties. The list makes no claim to describe every possible subject.

All three local providers saw the same 32 calibration and 32 evaluation tasks, with no answer keys or previous responses in the prompt. The author supplied the questions, statements and expected source and domain. Each model nominated a line and domain or abstained. The trial recorded 192 responses and verified them against cold reads. The reader independently checked the property, place, subject, source span and replacement chain. Removing every nomination gave the same decisions.

| Job | B complete | D complete | E complete | Reader positives | Reader holds | Visual positives resolved |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Capture | 0/8 | 2/8 | 0/8 | 3/6 | 2/2 | 1/2 |
| Interpretation | 0/8 | 0/8 | 0/8 | 2/6 | 2/2 | 1/2 |
| Correction | 0/8 | 1/8 | 0/8 | 3/6 | 2/2 | 0/2 |
| Retrieval | 0/8 | 0/8 | 1/8 | 3/6 | 2/2 | 1/2 |
| Total | 0/32 | 3/32 | 1/32 | 11/24 | 8/8 | 3/8 |

The reader released no unsupported answer. All thirteen missed positives lacked an unambiguous recognised subject or property in the request. For example, the field called outline colour was expressed as the colour around the outside. The two visual corrections were missed. The next comparison should use a new author and focus on property paraphrases and the evidence needed to distinguish a change that happened from a proposed one.

## Where the facts went

We separately wrote the 108 evaluation statements to an isolated vault, reopened it and checked the entire ordered prompt and reply cut. The experimental index was rebuilt from the original prompt bodies by fixture project, subject, property, place and domain. No assistant reply became a source. The cycle compared a natural question against a lookup supplied with the expected subject, property and place. With that information supplied, all 24 expected source IDs matched, including the eight visual cases. None of 120 substitutions of another domain returned a record. This checks the typed lookup under its declared schema. It cannot measure open-ended question interpretation. The index is rebuilt in memory. Production placement and storage are unchanged.

## Histories and selection

The archive separates calibration from evaluation in each job and provider history. It records input and response receipts, the requested job, proposed line, entity, scope, domain and source matches, the checked answer, evidence offsets, reason and generation time. The caller supplied the job. B was the smaller E78 candidate leader. D and E were larger local instruction models with approximately 1.5 and 1.7 billion parameters. One adapter reported a control token type warning. The short output budget and compact code format limit this experiment.

| Provider | Right name | Full scope | Exact source | Correct domain | Correct holds | Invalid output | Median generation |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| B | 1/24 | 0/24 | 0/24 | 0/24 | 0/8 | 30/32 | 1,140 ms |
| D | 23/24 | 15/24 | 14/24 | 3/24 | 0/8 | 0/32 | 1,673 ms |
| E | 14/24 | 6/24 | 6/24 | 6/24 | 0/8 | 10/32 | 2,522 ms |

The first four columns cover positives only. A response can identify a subject and still select the wrong place, property or revision. D returned the same second-line wording code on 19 tasks. Invalid responses receive no credit. E78 used a different task and output format, so its raw rates cannot be compared directly.

The frozen calibration totals were 0/32, 5/32 and 1/32. D was the strongest fixed comparator. It achieved 3/32 held out. The selector abstained on all four jobs. Selection coverage was zero and conditional accuracy is undefined. Neither model size nor a name match provides a basis for automatic routing.

## Order and task decomposition

Every positive had the correct subject name on line one. Always selecting that line would match all 24 names and only four exact sources. Six positives and two holds included multiple subject names. After inspecting the main results, we reran D on these eight with the other subject first. We preserved the original event order within each subject. Five of the eight source selections changed. The independent reader changed none. No original-order score was replaced.

A separate request asked D only for a source ordinal. The catalogue supplied its property domain. Complete decisions improved from 3/32 to 12/32, including one correct hold. The exact positive selections fell from 14/24 to 11/24. Seven responses broke the format. Only five of the eleven correct nominations also had a verified positive from the reader. With the other subject first, four of eight decisions were complete and five source choices changed. These 48 additional generations are exploratory. They contribute nothing to the frozen calibration. A fresh comparison should randomise source positions within valid histories and include competing subjects more often.

## Verified use and the full score

A separate ten-turn scripted project wrote a source and later replies through the bridge. Every return was observed before the later reply. The cold read had to reproduce every source ID, reply ID and text. The trial required an exact qualifying quotation using the reference boundary and comparison routines on ASCII, or an explicit reference to a returned record. It refused ambiguous or common spans and altered or missing source bodies. A later quote counts once per citing session. The application kept its observed source score of zero after reopening.

The reference replay bound the same prompt and reply bytes to a separate synthetic log. It supplied an explicit project setting and a scripted matching display as reference premises. It checked the source seal and content digest, then replayed the evidence through the reference state fold. Full replay and incremental results agreed. The curve below belongs to that reference log alone. The trial did not persist any grade change in the application.

| Reference stage | Links | Constraint | Adaptation | Display score | Items short of Durable |
| --- | ---: | ---: | ---: | ---: | ---: |
| Source with display and setting | 3 | 1 | 1 | 48 | 7 |
| Next human prompt | 3 | 1 | 2 | 120 | 6 |
| Unused return and short quotation | 3 | 1 | 2 | 120 | 6 |
| First qualifying quotation | 4 | 2 | 3 | 120 | 3 |
| Another qualifying quotation in the same session | 4 | 2 | 3 | 120 | 3 |
| Second quoting session | 5 | 3 | 4 | 192 | 1 |
| Third quoting session | 6 | 4 | 5 | 336 | 0 |
| Separate ID-only citation | 7 | 4 | 5 | 336 | 0 |

Intact stayed at six. The first qualifying quote halved the remaining gap while the score stayed at 120. Report the component counts and gaps alongside the score. The integration work still needed is recording verified use through the application capture path and proving the same progression from its persisted events, including refusals and reversals. No read or model nomination alone earns credit.

## Reproduction and limits

See the [protocol](../../../../spikes/blind-recall/domain-performance.md). Main run at `8e770a9`. The local `E79-domains` archive retains source and response receipts, generation frames, runtime and weight digests, policies, per-job histories, the use replay and the order follow-up. The 264-file manifest has SHA-256 `9ecdccdc8bdd8bb35665694a84eb5a12a5b6280523b7743ffcceb09de98e2297`. The two temporary larger weight files were released after measurement. Replaying the saved decisions needs no model installation. These are local checks. CI and independent final review remain outstanding.
