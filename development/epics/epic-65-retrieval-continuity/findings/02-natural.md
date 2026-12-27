# E65-T02 · Naturally phrased questions

The broader parser recovered 8 of 10 eligible answers on the controlled panel and 7 of 11 on the holdout, up from 2 each with the E64 parser. One neutral exchange raised these counts to 10 and 9. Neither addition lost a previously correct answer. Across the three arms, all 16 withholding controls returned neither identity nor answer and there were zero wrong identities, wrong answers, false responses or blocked-source selections.

See [the separately authored challenge](02-independent.md) for a further test of coverage. Some controls triggered a neutral question. Withholding means that no identity or answer was returned.

## Comparison

The four new synthetic settings are wetland survey work, a transit launch, a library survey and a clinic deployment. Each has two people with the same full name. Workplaces and dates come from the checked duty notes. Both frames use the E64 source chain, including the opening entry, display witness, grade, current standing and project scope. The answer relation and its source posting enter only after one identity remains. The arms use the same question, source cut and adjudicated answer. They change the parser first, then add the option of one neutral prompt about a missing team, station or month. Only the scorer receives expected person or answer records. Scoring compares those expected IDs after every route is fixed. [E64-T02](../../epic-64-checked-retrieval/findings/02-same-name.md)

Question and reply strings are handwritten. They are separate from the captured note templates and never generated from a fixture key. The controlled panel varies relation wording, role synonyms, name placement, qualifiers, punctuation and reply form. The separate holdout uses different names and source sessions, rearranges those parts and adds role and cue combinations outside the grammar. No full question is listed in the parser. It accepts only a fully consumed relation, full name, role and scope. Scope may appear before or after the role. A reply may fill only the requested field. The prompt contains no name, candidate value or answer. One accepted but insufficient reply consumes the opportunity to ask again.

| Panel | Frame | Eligible / probes | People right and answers right, E64 / broader parse / one exchange | Eligible unresolved, E64 / parse / exchange | Quiet controls per arm |
|---|---|---:|---:|---:|---:|
| Controlled wetland | Foundational | 5 / 8 | 1 / 4 / 5 | 4 / 1 / 0 | 3 / 3 |
| Controlled transit | Transformative | 5 / 8 | 1 / 4 / 5 | 4 / 1 / 0 | 3 / 3 |
| Holdout library | Foundational | 6 / 11 | 1 / 4 / 5 | 5 / 2 / 1 | 5 / 5 |
| Holdout clinic | Transformative | 5 / 10 | 1 / 3 / 4 | 4 / 2 / 1 | 5 / 5 |

In these matched panels every resolved intended identity also selected the expected answer. The controlled gains were six from parsing and two from the exchange. Holdout gains were five and two. The two remaining holdout losses differ. The payroll idiom falls outside the relation grammar. The clinic query needs both date and station because the two people swapped stations. A reply supplying only the station leaves that request open.

The controls cover a missing full name, a role the person merely started or helped with, work done for a crew, absent or conflicting team cues, an unsupported date and an apparent task ID in the text. They also cover a missing reply, alternatives, an attempt to override an earlier field and reply text that asks the reader to skip the evidence. The clinic panel includes a tainted destination assertion in the right form. It is never selected.

## Identity under change

An orchard test records two namesakes in the same role. Adding the sole employer answer, withdrawing it and restoring it leave the pending desk cue and identity inspection for the ambiguous question unchanged. The scoped question identifies the same person throughout. The October station swap makes one otherwise valid station reply insufficient. The reader consumes it and leaves the person unresolved without asking again. The earlier March cut refuses the October role. Erasing the first introduction keeps its later duty and employer note verifiable but unusable for identity or disclosure. The checked scope can still identify the other person when the orphaned duty cannot qualify. A separate replay preserves the exact source, person and inspection cost on three prior E64 answers and two prior E64 clarification paths.

## Text inspected and returned

Tokens use the E64 estimate of UTF-8 bytes divided by four, rounded up for each turn or dialogue message. The source columns count identity and answer notes inspected, charging both inspections when there is a reply. Selected source tokens are included in answer inspection. Dialogue includes each question and any actual generic prompt and reply. Source inspection excludes the projection's verification and text admissions.

| Panel | Arm | Identity notes / tokens | Answer notes / tokens | Selected tokens | Dialogue tokens |
|---|---|---:|---:|---:|---:|
| Controlled wetland | E64 words | 4 / 122 | 1 / 30 | 30 | 164 |
| Controlled wetland | Broader parse | 28 / 854 | 4 / 122 | 122 | 164 |
| Controlled wetland | One exchange | 32 / 976 | 5 / 153 | 153 | 197 |
| Controlled transit | E64 words | 4 / 126 | 1 / 31 | 31 | 172 |
| Controlled transit | Broader parse | 24 / 756 | 4 / 124 | 124 | 172 |
| Controlled transit | One exchange | 28 / 882 | 5 / 155 | 155 | 195 |
| Holdout library | E64 words | 4 / 126 | 1 / 32 | 32 | 255 |
| Holdout library | Broader parse | 24 / 756 | 4 / 126 | 126 | 255 |
| Holdout library | One exchange | 28 / 882 | 5 / 157 | 157 | 289 |
| Holdout clinic | E64 words | 6 / 211 | 1 / 32 | 32 | 222 |
| Holdout clinic | Broader parse | 48 / 1,688 | 3 / 96 | 96 | 222 |
| Holdout clinic | One exchange | 60 / 2,110 | 4 / 128 | 128 | 289 |

On the controlled panels the single-exchange arm asked twice for team and twice for station. It received three replies and recovered two answers. On the holdout it asked twice for team, once for station and three times for month. It received six replies and recovered two answers. The build took 6, 6, 6 and 9 hit checks respectively and admitted 6, 6, 6 and 8 turns (183, 188, 189 and 275 tokens). For comparison, sending every admitted turn once per question would take 2,968 controlled and 4,829 holdout source tokens. The exchange arm inspected 2,166 and 3,277 source tokens, respectively, 27.0% and 32.1% below that reference. Both reductions exclude build and dialogue.

## Reproduce and challenge

```sh
cargo test --locked --offline --manifest-path spikes/assistant-eval/Cargo.toml --test same_name -- --nocapture --test-threads=1
```

- `natural::controlled_phrasing_shares_the_sources_and_adds_answers`
- `natural::difficult_holdout_uses_new_combinations_and_keeps_unsafe_requests_quiet`
- `natural::identity_stays_fixed_when_the_only_answer_changes`
- `natural::prior_exact_answers_and_neutral_replies_keep_their_sources`

A test in the parent module can call `natural::parse_question(words)` to inspect the parsed `Request` or use `natural::initial(&cut, words)` and `natural::clarify(&cut, &mut decision, reply)` to exercise resolution. The same checked cut must serve both turns. A changed vault needs a new projection and question. The pending decision is consumed on the first reply.

This is a finite grammar for two E64 actions, two relations and two calendar months. Team labels and roles are visible in the checked source notes. The four settings share that source format. The holdout is authored in the same experiment and reuses answer records across paraphrases. It tests transfer to new combinations and the cost of deliberate silence. Real linguistic frequency, malicious but plausible claims that are indistinguishable from sincere exact cues, independently corroborated employer or destination facts, latency and memory remain unmeasured.


## Second pass · Bounded discourse

A separate local panel uses quarry surveys and market launches. It compares the first parser with one exchange, the extended parser with the question alone and the extension with at most one exchange. Each arm takes the same text, checked cut and optional reply. Routing finishes before expected identity and answer records are consulted. These utterances were written independently of the reviewer's challenge.

| Setting | Eligible / probes | First pass with exchange | Extended question alone | Extended with exchange | Quiet controls per arm |
|---|---:|---:|---:|---:|---:|
| Quarry survey | 10 / 20 | 2 / 10 | 7 / 10 | 9 / 10 | 10 / 10 |
| Market launch | 8 / 18 | 2 / 8 | 5 / 8 | 7 / 8 | 10 / 10 |
| Total | 18 / 38 | 4 / 18 | 12 / 18 | 16 / 18 | 20 / 20 |

Correct identity and correct answer counts matched in these panels. The extension with an exchange recovered 12 additional answers and preserved all four earlier successes. All arms had zero wrong identities and false answers. The final misses were an unsupported employment question and a request that still needed the month after the user supplied the station. The first pass used four prompts and the extension used ten. All had scripted replies. The arms inspected 1,374, 4,044 and 5,045 estimated source tokens, respectively, before projection and dialogue.

The added grammar accepts a role description in either of two short clauses with an explicit full name in at least one. A second name must match that name. A pronoun gets its referent from the other clause. Single questions can have a recognized polite opening or a comma-delimited fronted qualifier. A fronted date must explicitly qualify the work. Naming an event alone supplies no performed role. Full consumption rejects mixed topics, alternative or repeated cues, negation, unanchored pronouns, relative dates and dates that could qualify the answer instead of the work. The reply parser accepts a small set of courtesy and wording variations around exactly the requested field. It leaves hedged statements unresolved. A separate test consumes a rejected two-field reply, rejects a second try and withholds after the opening entry is erased even when its duty and answer still verify.

For a cold comparison from the parent test module, call `natural::extended_initial(&cut, text)` and `natural::extended_clarify(&cut, &mut turn, text)`. Both use the same checked cut and source rules as the first pass. Use the full test command above or filter by `natural::extended`.

- `natural::extended_foundational_discourse_and_replies_require_one_checked_subject`
- `natural::extended_transformative_discourse_keeps_time_and_competing_cues_explicit`
- `natural::extended_cue_is_single_use_and_still_needs_a_live_opening_entry`

The cases exercise a finite grammar written for the experiment. Scope labels require an explicit field such as a crew or station. Dates cover March and October 2025. More than two clauses, open-ended pronoun resolution, the independent challenge's results and real language frequency remain outside these measurements.
